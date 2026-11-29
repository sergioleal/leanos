//! Driver SDHCI (SD Host Controller Interface): o padrão de controladora de
//! cartão SD usado no Pi 4 (EMMC2) e no Pi 5/500. Modo simples: sem DMA,
//! sem interrupções, lendo um bloco de 512 bytes por vez pela "porta de dados".
//!
//! Sequência de inicialização do cartão (SD Physical Layer Simplified Spec):
//!   CMD0 (reset) -> CMD8 (tensão) -> ACMD41 (até ficar pronto) -> CMD2 (CID)
//!   -> CMD3 (endereço relativo) -> CMD9 (CSD: capacidade) -> CMD7 (seleciona)
//!   -> ACMD6 (barramento de 4 bits) -> CMD17 para ler blocos.

use crate::arch::timer;
use core::ptr::{read_volatile, write_volatile};

// Registradores
const BLKSIZECNT: usize = 0x04;
const ARG1: usize = 0x08;
const CMDTM: usize = 0x0C; // transfer mode (16 bits baixos) + comando (16 altos)
const RESP0: usize = 0x10;
const DATA: usize = 0x20;
const STATUS: usize = 0x24; // present state
const CONTROL0: usize = 0x28; // host ctrl 1 | power | block gap | wakeup
const CONTROL1: usize = 0x2C; // clock | timeout | software reset
const INTERRUPT: usize = 0x30; // status de interrupção (escreva 1 para limpar)
const INT_STATUS_ENABLE: usize = 0x34; // quais bits podem aparecer no status
const INT_SIGNAL_ENABLE: usize = 0x38; // quais bits geram IRQ de verdade
const CAPABILITIES: usize = 0x40;
const HOST_VERSION: usize = 0xFC;

// Bits
const ST_CMD_INHIBIT: u32 = 1 << 0;
const ST_DAT_INHIBIT: u32 = 1 << 1;
const ST_CARD_INSERTED: u32 = 1 << 16;
const INT_CMD_DONE: u32 = 1 << 0;
const INT_DATA_DONE: u32 = 1 << 1;
const INT_WRITE_RDY: u32 = 1 << 4;
const INT_READ_RDY: u32 = 1 << 5;
const INT_ERROR: u32 = 1 << 15;
const C1_CLK_INTLEN: u32 = 1 << 0;
const C1_CLK_STABLE: u32 = 1 << 1;
const C1_CLK_EN: u32 = 1 << 2;
const C1_SRST_HC: u32 = 1 << 24;
const C1_SRST_CMD: u32 = 1 << 25;
const C1_SRST_DATA: u32 = 1 << 26;

// Formato do comando: índice << 8 | tipo de resposta | verificações | dados
const RESP_NONE: u32 = 0;
const RESP_136: u32 = 1; // R2
const RESP_48: u32 = 2 | (1 << 3) | (1 << 4); // R1, R6, R7: com CRC e índice
const RESP_48_BUSY: u32 = 3 | (1 << 3) | (1 << 4); // R1b
const RESP_48_NOCRC: u32 = 2; // R3 (OCR)
const DATA_PRESENT: u32 = 1 << 5; // no registrador de COMANDO (16 bits altos)
// Bits do modo de transferência (16 bits baixos). Atenção: MULTI usa o mesmo número
// de bit que DATA_PRESENT, mas em outro registrador.
const TM_BLKCNT: u32 = 1 << 1;
const TM_AUTOCMD12: u32 = 1 << 2;
const TM_READ: u32 = 1 << 4;
const TM_MULTI: u32 = 1 << 5;

#[derive(Debug)]
#[allow(dead_code)] // os campos aparecem nas mensagens de erro (Debug)
pub enum SdError {
    NoCard,
    Timeout(&'static str),
    Command(u32, u32), // (comando, status de erro)
    NotSupported,
}

#[derive(Clone)]
pub struct Sdhci {
    base: usize,
    rca: u32,
    /// SDHC/SDXC endereçam por bloco; SDSC (antigos, até 2 GB) por byte.
    block_addressing: bool,
    pub capacity_bytes: u64,
    pub version: u32,
}

impl Sdhci {
    fn r(&self, off: usize) -> u32 {
        unsafe { read_volatile((self.base + off) as *const u32) }
    }
    fn w(&self, off: usize, v: u32) {
        unsafe { write_volatile((self.base + off) as *mut u32, v) }
    }

    fn wait(&self, what: &'static str, us: u64, mut done: impl FnMut() -> bool) -> Result<(), SdError> {
        let deadline = timer::uptime_us() + us;
        while !done() {
            if timer::uptime_us() > deadline {
                return Err(SdError::Timeout(what));
            }
            core::hint::spin_loop();
        }
        Ok(())
    }

    /// Tenta inicializar o cartão na controladora em `base`.
    pub fn new(base: usize) -> Result<Self, SdError> {
        let mut sd = Sdhci { base, rca: 0, block_addressing: false, capacity_bytes: 0, version: 0 };
        sd.version = (sd.r(HOST_VERSION) >> 16) & 0xFF;

        // Reset completo da controladora.
        sd.w(CONTROL1, sd.r(CONTROL1) | C1_SRST_HC);
        sd.wait("reset", 100_000, || sd.r(CONTROL1) & C1_SRST_HC == 0)?;

        if sd.r(STATUS) & ST_CARD_INSERTED == 0 {
            return Err(SdError::NoCard);
        }

        // Alimentação do barramento em 3,3 V.
        sd.w(CONTROL0, (sd.r(CONTROL0) & !0xFF00) | (0x0F << 8));
        // Clock inicial lento (400 kHz) exigido durante a identificação.
        sd.set_clock(400_000)?;
        // Timeout de dados máximo; habilita todos os bits de status, mas sem
        // gerar IRQ (fazemos polling).
        sd.w(CONTROL1, (sd.r(CONTROL1) & !(0xF << 16)) | (0xE << 16));
        sd.w(INT_STATUS_ENABLE, 0xFFFF_FFFF);
        sd.w(INT_SIGNAL_ENABLE, 0);
        sd.w(INTERRUPT, 0xFFFF_FFFF);
        timer::delay_us(2000);

        sd.cmd(0, RESP_NONE, 0)?; // GO_IDLE_STATE
        let v2 = match sd.cmd(8, RESP_48, 0x1AA) {
            Ok(r) => r & 0xFFF == 0x1AA, // cartão SD 2.0+
            Err(_) => {
                sd.reset_line(C1_SRST_CMD);
                false
            }
        };

        // ACMD41 até o cartão dizer que terminou de ligar (bit 31 do OCR).
        let hcs = if v2 { 1 << 30 } else { 0 };
        let mut ocr = 0;
        for _ in 0..1000 {
            sd.cmd(55, RESP_48, 0)?;
            ocr = sd.cmd(41, RESP_48_NOCRC, hcs | 0x00FF_8000)?;
            if ocr & (1 << 31) != 0 {
                break;
            }
            timer::delay_us(1000);
        }
        if ocr & (1 << 31) == 0 {
            return Err(SdError::Timeout("ACMD41"));
        }
        sd.block_addressing = ocr & (1 << 30) != 0;

        sd.cmd(2, RESP_136, 0)?; // ALL_SEND_CID
        sd.rca = sd.cmd(3, RESP_48, 0)? >> 16; // SEND_RELATIVE_ADDR
        sd.cmd(9, RESP_136, sd.rca << 16)?; // SEND_CSD
        sd.capacity_bytes = sd.parse_csd();
        sd.cmd(7, RESP_48_BUSY, sd.rca << 16)?; // SELECT_CARD

        // Barramento de 4 bits (ACMD6) e clock de trabalho de 25 MHz.
        sd.cmd(55, RESP_48, sd.rca << 16)?;
        sd.cmd(6, RESP_48, 2)?;
        sd.w(CONTROL0, sd.r(CONTROL0) | (1 << 1));
        sd.set_clock(25_000_000)?;
        if !sd.block_addressing {
            sd.cmd(16, RESP_48, 512)?; // SET_BLOCKLEN
        }
        Ok(sd)
    }

    fn reset_line(&self, bit: u32) {
        self.w(CONTROL1, self.r(CONTROL1) | bit);
        let _ = self.wait("reset de linha", 100_000, || self.r(CONTROL1) & bit == 0);
    }

    fn set_clock(&self, hz: u32) -> Result<(), SdError> {
        // Clock base informado nas capabilities (MHz, bits 15:8). Se vier 0
        // (algumas controladoras Broadcom), assume 100 MHz. VERIFICAR no Pi 500.
        let mut base_mhz = (self.r(CAPABILITIES) >> 8) & 0xFF;
        if base_mhz == 0 {
            base_mhz = 100;
        }
        let base = base_mhz * 1_000_000;
        // SDHCI 3.0: divisor de 10 bits, clock = base / (2 * div).
        let mut div = base.div_ceil(2 * hz);
        div = div.min(0x3FF);
        let c1 = self.r(CONTROL1) & !0xFFFF;
        self.w(CONTROL1, c1);
        timer::delay_us(100);
        let divbits = ((div & 0xFF) << 8) | (((div >> 8) & 0x3) << 6);
        self.w(CONTROL1, c1 | divbits | C1_CLK_INTLEN);
        self.wait("clock estavel", 100_000, || self.r(CONTROL1) & C1_CLK_STABLE != 0)?;
        self.w(CONTROL1, self.r(CONTROL1) | C1_CLK_EN);
        timer::delay_us(100);
        Ok(())
    }

    /// Envia um comando e devolve RESP0.
    fn cmd(&self, index: u32, resp: u32, arg: u32) -> Result<u32, SdError> {
        self.cmd_data(index, resp, arg, 0, false)
    }

    /// `tm` = bits do modo de transferência (16 bits baixos do CMDTM); `data` = o
    /// comando tem fase de dados (bit DATA_PRESENT, nos 16 bits altos).
    fn cmd_data(&self, index: u32, resp: u32, arg: u32, tm: u32, data: bool) -> Result<u32, SdError> {
        let inhibit = if resp == RESP_48_BUSY || data {
            ST_CMD_INHIBIT | ST_DAT_INHIBIT
        } else {
            ST_CMD_INHIBIT
        };
        self.wait("linha de comando livre", 100_000, || self.r(STATUS) & inhibit == 0)?;
        self.w(INTERRUPT, 0xFFFF_FFFF);
        self.w(ARG1, arg);
        let present = if data { DATA_PRESENT } else { 0 };
        self.w(CMDTM, ((index << 8 | resp | present) << 16) | tm);
        self.wait("resposta", 500_000, || self.r(INTERRUPT) & (INT_CMD_DONE | INT_ERROR) != 0)?;
        let irq = self.r(INTERRUPT);
        if irq & INT_ERROR != 0 {
            self.w(INTERRUPT, 0xFFFF_FFFF);
            self.reset_line(C1_SRST_CMD | C1_SRST_DATA);
            return Err(SdError::Command(index, irq >> 16));
        }
        self.w(INTERRUPT, INT_CMD_DONE);
        Ok(self.r(RESP0))
    }

    /// Capacidade a partir do CSD (resposta de 136 bits; a SDHCI tira os 8 bits de CRC).
    fn parse_csd(&self) -> u64 {
        let r1 = self.r(RESP0 + 4);
        let r2 = self.r(RESP0 + 8);
        let r3 = self.r(RESP0 + 12);
        let structure = (r3 >> 22) & 0x3;
        if structure == 1 {
            // CSD 2.0 (SDHC/SDXC): C_SIZE nos bits 69:48 => (C_SIZE+1) * 512 KiB.
            let c_size = (r1 >> 8) & 0x3F_FFFF;
            (c_size as u64 + 1) * 512 * 1024
        } else {
            // CSD 1.0 (SDSC).
            let read_bl_len = (r2 >> 8) & 0xF;
            let c_size = ((r2 & 0x3) << 10) | (r1 >> 22);
            let mult = (r1 >> 7) & 0x7;
            (c_size as u64 + 1) << (mult + 2) << read_bl_len
        }
    }

    /// Lê um bloco de 512 bytes.
    pub fn read_block(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
        let addr = if self.block_addressing { lba } else { lba * 512 };
        let addr = u32::try_from(addr).map_err(|_| SdError::NotSupported)?;
        self.w(BLKSIZECNT, (1 << 16) | 512);
        self.cmd_data(17, RESP_48, addr, TM_READ, true)?; // READ_SINGLE_BLOCK
        self.wait("dados", 500_000, || self.r(INTERRUPT) & (INT_READ_RDY | INT_ERROR) != 0)?;
        if self.r(INTERRUPT) & INT_ERROR != 0 {
            let e = self.r(INTERRUPT) >> 16;
            self.w(INTERRUPT, 0xFFFF_FFFF);
            self.reset_line(C1_SRST_DATA);
            return Err(SdError::Command(17, e));
        }
        self.w(INTERRUPT, INT_READ_RDY);
        for chunk in buf.chunks_exact_mut(4) {
            chunk.copy_from_slice(&self.r(DATA).to_le_bytes());
        }
        self.wait("fim da transferencia", 500_000, || self.r(INTERRUPT) & INT_DATA_DONE != 0)?;
        self.w(INTERRUPT, INT_DATA_DONE);
        Ok(())
    }

    /// Lê `buf.len() / 512` blocos seguidos (múltiplo de 512 bytes, até 65535 blocos) a partir de `lba`.
    /// Um comando só (CMD18 + auto CMD12) em vez de um CMD17 por setor: o cartão manda os blocos
    /// em sequência e o custo por setor cai muito (o pacote de 45 MiB levava 16,7 s com CMD17).
    pub fn read_blocks(&self, lba: u64, buf: &mut [u8]) -> Result<(), SdError> {
        let n = buf.len() / 512;
        if n == 0 || buf.len() % 512 != 0 || n > 0xFFFF {
            return Err(SdError::NotSupported);
        }
        if n == 1 {
            let b: &mut [u8; 512] = (&mut buf[..]).try_into().unwrap();
            return self.read_block(lba, b);
        }
        let addr = if self.block_addressing { lba } else { lba * 512 };
        let addr = u32::try_from(addr).map_err(|_| SdError::NotSupported)?;
        self.w(BLKSIZECNT, ((n as u32) << 16) | 512);
        self.cmd_data(18, RESP_48, addr, TM_READ | TM_MULTI | TM_BLKCNT | TM_AUTOCMD12, true)?; // READ_MULTIPLE_BLOCK
        for block in buf.chunks_exact_mut(512) {
            self.wait("dados", 500_000, || self.r(INTERRUPT) & (INT_READ_RDY | INT_ERROR) != 0)?;
            if self.r(INTERRUPT) & INT_ERROR != 0 {
                let e = self.r(INTERRUPT) >> 16;
                self.w(INTERRUPT, 0xFFFF_FFFF);
                self.reset_line(C1_SRST_DATA | C1_SRST_CMD);
                return Err(SdError::Command(18, e));
            }
            self.w(INTERRUPT, INT_READ_RDY);
            for word in block.chunks_exact_mut(4) {
                word.copy_from_slice(&self.r(DATA).to_le_bytes());
            }
        }
        self.wait("fim da transferencia", 500_000, || self.r(INTERRUPT) & (INT_DATA_DONE | INT_ERROR) != 0)?;
        if self.r(INTERRUPT) & INT_ERROR != 0 {
            let e = self.r(INTERRUPT) >> 16;
            self.w(INTERRUPT, 0xFFFF_FFFF);
            self.reset_line(C1_SRST_DATA | C1_SRST_CMD);
            return Err(SdError::Command(18, e));
        }
        self.w(INTERRUPT, INT_DATA_DONE);
        Ok(())
    }

    /// Escreve `data` (múltiplo de 512 bytes, até 65535 blocos) a partir do bloco `lba`.
    /// Um bloco: CMD24. Vários: CMD25 com "auto CMD12" (a controladora manda o
    /// comando de parada sozinha), que é muito mais rápido que um comando por
    /// bloco, porque o cartão grava os blocos seguidos sem reiniciar a gravação.
    pub fn write_blocks(&self, lba: u64, data: &[u8]) -> Result<(), SdError> {
        let n = data.len() / 512;
        if n == 0 || data.len() % 512 != 0 || n > 0xFFFF {
            return Err(SdError::NotSupported);
        }
        let addr = if self.block_addressing { lba } else { lba * 512 };
        let addr = u32::try_from(addr).map_err(|_| SdError::NotSupported)?;
        self.w(BLKSIZECNT, ((n as u32) << 16) | 512);
        let (index, tm) = if n == 1 { (24, 0) } else { (25, TM_MULTI | TM_BLKCNT | TM_AUTOCMD12) };
        self.cmd_data(index, RESP_48, addr, tm, true)?;
        for block in data.chunks_exact(512) {
            self.wait("buffer de escrita", 1_000_000, || self.r(INTERRUPT) & (INT_WRITE_RDY | INT_ERROR) != 0)?;
            if self.r(INTERRUPT) & INT_ERROR != 0 {
                let e = self.r(INTERRUPT) >> 16;
                self.w(INTERRUPT, 0xFFFF_FFFF);
                self.reset_line(C1_SRST_DATA | C1_SRST_CMD);
                return Err(SdError::Command(index, e));
            }
            self.w(INTERRUPT, INT_WRITE_RDY);
            for word in block.chunks_exact(4) {
                self.w(DATA, u32::from_le_bytes([word[0], word[1], word[2], word[3]]));
            }
        }
        // Fim da transferência: com auto CMD12 o cartão pode demorar a sair de "ocupado".
        self.wait("fim da escrita", 3_000_000, || self.r(INTERRUPT) & (INT_DATA_DONE | INT_ERROR) != 0)?;
        if self.r(INTERRUPT) & INT_ERROR != 0 {
            let e = self.r(INTERRUPT) >> 16;
            self.w(INTERRUPT, 0xFFFF_FFFF);
            self.reset_line(C1_SRST_DATA | C1_SRST_CMD);
            return Err(SdError::Command(index, e));
        }
        self.w(INTERRUPT, INT_DATA_DONE);
        self.wait("cartao ocupado", 3_000_000, || self.r(STATUS) & ST_DAT_INHIBIT == 0)?;
        Ok(())
    }
}
