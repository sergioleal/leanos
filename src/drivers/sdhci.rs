//! Driver SDHCI (SD Host Controller Interface): o padrão de controladora de
//! cartão SD usado no Pi 4 (EMMC2) e no Pi 5/500. Modo simples: sem DMA,
//! sem interrupções, lendo um bloco de 512 bytes por vez pela "porta de dados".
//!
//! Sequência de inicialização do cartão (SD Physical Layer Simplified Spec):
//!   CMD0 (reset) -> CMD8 (tensão) -> ACMD41 (até ficar pronto) -> CMD2 (CID)
//!   -> CMD3 (endereço relativo) -> CMD9 (CSD: capacidade) -> CMD7 (seleciona)
//!   -> ACMD6 (barramento de 4 bits) -> CMD17 para ler blocos.

use crate::arch::timer;
use alloc::format;
use alloc::string::String;
use core::fmt::Write;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU64, Ordering};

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
    /// Registradores de identificação lidos no init: CID e CSD (R2) e OCR (resposta do ACMD41).
    cid: [u32; 4],
    csd: [u32; 4],
    ocr: u32,
    /// Clock de trabalho real (Hz) e largura do barramento.
    clock_hz: u32,
    bus_bits: u32,
}

// ---------------------------------------------------------------- estatísticas por tipo de comando
//
// Cada chamada pública que mexe no cartão (CMD17/18/24/25) é cronometrada. A controladora é polling e as
// chamadas rodam sob a trava do barramento (IRQs desligadas), então a duração de UMA chamada é exatamente o
// tempo contínuo em que a CPU fica presa no driver (o que pode causar pausas no áudio).

pub struct Classe {
    n: AtomicU64,
    total_us: AtomicU64,
    max_us: AtomicU64,
    bytes: AtomicU64,
}

impl Classe {
    const fn nova() -> Self {
        Classe { n: AtomicU64::new(0), total_us: AtomicU64::new(0), max_us: AtomicU64::new(0), bytes: AtomicU64::new(0) }
    }
}

const CLASSE0: Classe = Classe::nova();
/// 0 = CMD17 (leitura de 1 bloco), 1 = CMD18 (leitura de vários), 2 = CMD24 (escrita de 1), 3 = CMD25 (vários).
static CLASSES: [Classe; 4] = [CLASSE0; 4];
const NOMES: [&str; 4] = ["cmd17", "cmd18", "cmd24", "cmd25"];
static ERROS: AtomicU64 = AtomicU64::new(0);
static PICO_US: AtomicU64 = AtomicU64::new(0);

fn registra(classe: usize, t0: u64, bytes: usize, ok: bool) {
    let dt = timer::uptime_us().saturating_sub(t0);
    let c = &CLASSES[classe];
    c.n.fetch_add(1, Ordering::Relaxed);
    c.total_us.fetch_add(dt, Ordering::Relaxed);
    c.max_us.fetch_max(dt, Ordering::Relaxed);
    c.bytes.fetch_add(bytes as u64, Ordering::Relaxed);
    PICO_US.fetch_max(dt, Ordering::Relaxed);
    if !ok {
        ERROS.fetch_add(1, Ordering::Relaxed);
    }
}

/// Tempo total (us) que as chamadas ao cartão passaram dentro do driver, desde o último `zera_estatisticas`.
pub fn ocupado_us() -> u64 {
    CLASSES.iter().map(|c| c.total_us.load(Ordering::Relaxed)).sum()
}

pub fn zera_estatisticas() {
    for c in CLASSES.iter() {
        c.n.store(0, Ordering::Relaxed);
        c.total_us.store(0, Ordering::Relaxed);
        c.max_us.store(0, Ordering::Relaxed);
        c.bytes.store(0, Ordering::Relaxed);
    }
    ERROS.store(0, Ordering::Relaxed);
    PICO_US.store(0, Ordering::Relaxed);
}

/// Estatísticas em texto `chave=valor` (uma por linha).
pub fn texto_estatisticas() -> String {
    let mut t = String::new();
    for (i, c) in CLASSES.iter().enumerate() {
        let n = c.n.load(Ordering::Relaxed);
        let tot = c.total_us.load(Ordering::Relaxed);
        let _ = writeln!(t, "{}_n={n}", NOMES[i]);
        let _ = writeln!(t, "{}_total_us={tot}", NOMES[i]);
        let _ = writeln!(t, "{}_media_us={}", NOMES[i], if n > 0 { tot / n } else { 0 });
        let _ = writeln!(t, "{}_max_us={}", NOMES[i], c.max_us.load(Ordering::Relaxed));
        let _ = writeln!(t, "{}_bytes={}", NOMES[i], c.bytes.load(Ordering::Relaxed));
    }
    let _ = writeln!(t, "ocupado_us={}", ocupado_us());
    let _ = writeln!(t, "pico_bloqueio_us={}", PICO_US.load(Ordering::Relaxed));
    let _ = writeln!(t, "erros={}", ERROS.load(Ordering::Relaxed));
    let _ = writeln!(t, "retentativas=0 (o driver nao retenta: um comando com erro e devolvido ao chamador)");
    t
}

/// Os 128 bits de uma resposta R2 (a SDHCI tira o byte de CRC: o valor vem deslocado 8 bits).
fn r2_u128(r: [u32; 4]) -> u128 {
    ((((r[3] as u128) << 96) | ((r[2] as u128) << 64) | ((r[1] as u128) << 32) | r[0] as u128) << 8) as u128
}

/// Bits `hi..=lo` (numeração do cartão, 127 = o mais significativo) de um registrador de 128 bits.
fn campo(v: u128, hi: u32, lo: u32) -> u64 {
    ((v >> lo) & ((1u128 << (hi - lo + 1)) - 1)) as u64
}

/// Bits `hi..=lo` de um bloco recebido (SD Status/CMD6: 512 bits, o bit 511 é o primeiro do primeiro byte).
fn bits(buf: &[u8], hi: u32, lo: u32) -> u32 {
    let total = (buf.len() * 8) as u32;
    let mut v = 0u32;
    for b in lo..=hi {
        let idx = ((total - 1 - b) / 8) as usize;
        let bit = (buf[idx] >> (b % 8)) & 1;
        v |= (bit as u32) << (b - lo);
    }
    v
}

fn ascii(c: u64) -> char {
    let b = c as u8;
    if (0x20..0x7F).contains(&b) { b as char } else { '?' }
}

fn fabricante(id: u64) -> &'static str {
    match id {
        0x01 => "Panasonic",
        0x02 => "Toshiba/Kioxia",
        0x03 => "SanDisk",
        0x06 => "Ritek",
        0x09 => "ATP",
        0x13 => "Kingmax",
        0x1B => "Samsung",
        0x1D => "ADATA",
        0x27 => "Phison",
        0x28 => "Lexar",
        0x31 => "Silicon Power",
        0x41 => "Kingston",
        0x45 => "Longsys/Foresee",
        0x6F => "STMicroelectronics",
        0x74 => "Transcend",
        0x76 => "Patriot",
        0x82 => "Sony",
        0x9C => "Angelbird/Hoodman",
        _ => "desconhecido",
    }
}

fn au_kib(c: u32) -> u32 {
    match c {
        1 => 16,
        2 => 32,
        3 => 64,
        4 => 128,
        5 => 256,
        6 => 512,
        7 => 1024,
        8 => 2048,
        9 => 4096,
        10 => 8192,
        11 => 12288,
        12 => 16384,
        13 => 24576,
        14 => 32768,
        15 => 65536,
        _ => 0,
    }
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
        let mut sd = Sdhci { base, rca: 0, block_addressing: false, capacity_bytes: 0, version: 0, cid: [0; 4], csd: [0; 4], ocr: 0, clock_hz: 0, bus_bits: 1 };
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
        sd.ocr = ocr;

        sd.cmd(2, RESP_136, 0)?; // ALL_SEND_CID
        sd.cid = [sd.r(RESP0), sd.r(RESP0 + 4), sd.r(RESP0 + 8), sd.r(RESP0 + 12)];
        sd.rca = sd.cmd(3, RESP_48, 0)? >> 16; // SEND_RELATIVE_ADDR
        sd.cmd(9, RESP_136, sd.rca << 16)?; // SEND_CSD
        sd.csd = [sd.r(RESP0), sd.r(RESP0 + 4), sd.r(RESP0 + 8), sd.r(RESP0 + 12)];
        sd.capacity_bytes = sd.parse_csd();
        sd.cmd(7, RESP_48_BUSY, sd.rca << 16)?; // SELECT_CARD

        // Barramento de 4 bits (ACMD6) e clock de trabalho de 25 MHz.
        sd.cmd(55, RESP_48, sd.rca << 16)?;
        sd.cmd(6, RESP_48, 2)?;
        sd.w(CONTROL0, sd.r(CONTROL0) | (1 << 1));
        sd.set_clock(25_000_000)?;
        sd.clock_hz = sd.clock_real(25_000_000);
        sd.bus_bits = 4;
        if !sd.block_addressing {
            sd.cmd(16, RESP_48, 512)?; // SET_BLOCKLEN
        }
        Ok(sd)
    }

    fn reset_line(&self, bit: u32) {
        self.w(CONTROL1, self.r(CONTROL1) | bit);
        let _ = self.wait("reset de linha", 100_000, || self.r(CONTROL1) & bit == 0);
    }

    /// Clock que o divisor escolhido por `set_clock(hz)` produz de fato.
    fn clock_real(&self, hz: u32) -> u32 {
        let mut base_mhz = (self.r(CAPABILITIES) >> 8) & 0xFF;
        if base_mhz == 0 {
            base_mhz = 100;
        }
        let base = base_mhz * 1_000_000;
        let div = base.div_ceil(2 * hz).clamp(1, 0x3FF);
        base / (2 * div)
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

    /// Lê um bloco de 512 bytes (CMD17).
    pub fn read_block(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
        let t0 = timer::uptime_us();
        let r = self.read_block_i(lba, buf);
        registra(0, t0, 512, r.is_ok());
        r
    }

    fn read_block_i(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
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
        let t0 = timer::uptime_us();
        let r = self.read_blocks_i(lba, buf);
        registra(1, t0, buf.len(), r.is_ok());
        r
    }

    fn read_blocks_i(&self, lba: u64, buf: &mut [u8]) -> Result<(), SdError> {
        let n = buf.len() / 512;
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
        let t0 = timer::uptime_us();
        let r = self.write_blocks_i(lba, data);
        registra(if n == 1 { 2 } else { 3 }, t0, data.len(), r.is_ok());
        r
    }

    fn write_blocks_i(&self, lba: u64, data: &[u8]) -> Result<(), SdError> {
        let n = data.len() / 512;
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

    /// Lê `buf.len()` bytes (8 ou 64) de um comando com fase de dados curta (ACMD51/ACMD13/CMD6 em modo consulta).
    fn le_bloco_curto(&self, cmd: u32, arg: u32, buf: &mut [u8]) -> Result<(), SdError> {
        self.w(BLKSIZECNT, (1 << 16) | buf.len() as u32);
        self.cmd_data(cmd, RESP_48, arg, TM_READ, true)?;
        self.wait("dados", 500_000, || self.r(INTERRUPT) & (INT_READ_RDY | INT_ERROR) != 0)?;
        if self.r(INTERRUPT) & INT_ERROR != 0 {
            let e = self.r(INTERRUPT) >> 16;
            self.w(INTERRUPT, 0xFFFF_FFFF);
            self.reset_line(C1_SRST_DATA | C1_SRST_CMD);
            return Err(SdError::Command(cmd, e));
        }
        self.w(INTERRUPT, INT_READ_RDY);
        for word in buf.chunks_exact_mut(4) {
            word.copy_from_slice(&self.r(DATA).to_le_bytes());
        }
        self.wait("fim da transferencia", 500_000, || self.r(INTERRUPT) & INT_DATA_DONE != 0)?;
        self.w(INTERRUPT, INT_DATA_DONE);
        Ok(())
    }

    /// Identificação do cartão e do modo de barramento em texto `chave=valor` (uma por linha). Lê o SCR (ACMD51),
    /// o SD Status (ACMD13) e a consulta CMD6 (modo "check": NÃO troca de modo) na hora; chame com a trava do
    /// barramento SD. O que o driver não consegue ler sai como `*_erro=...`.
    pub fn texto_identificacao(&self) -> String {
        let mut t = String::new();
        // ---- CID
        let cid = r2_u128(self.cid);
        let mid = campo(cid, 127, 120);
        let _ = writeln!(t, "cid_fabricante_id=0x{mid:02X}");
        let _ = writeln!(t, "cid_fabricante={}", fabricante(mid));
        let _ = writeln!(t, "cid_oem={}{}", ascii(campo(cid, 119, 112)), ascii(campo(cid, 111, 104)));
        let mut nome = String::new();
        for k in 0..5u32 {
            nome.push(ascii(campo(cid, 103 - 8 * k, 96 - 8 * k)));
        }
        let _ = writeln!(t, "cid_produto={nome}");
        let prv = campo(cid, 63, 56);
        let _ = writeln!(t, "cid_revisao={}.{}", prv >> 4, prv & 0xF);
        let _ = writeln!(t, "cid_serie=0x{:08X}", campo(cid, 55, 24));
        let _ = writeln!(t, "cid_data={}-{:02}", 2000 + campo(cid, 19, 12), campo(cid, 11, 8));
        let _ = writeln!(t, "cid_bruto={cid:032X}");
        // ---- CSD
        let csd = r2_u128(self.csd);
        let _ = writeln!(t, "csd_versao={}", if campo(csd, 127, 126) == 1 { "2.0 (SDHC/SDXC)" } else { "1.0 (SDSC)" });
        let tran = campo(csd, 103, 96);
        let unidade = [100u64, 1000, 10_000, 100_000][(tran & 7).min(3) as usize]; // kbit/s
        let mult = [0u64, 10, 12, 13, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 70, 80][((tran >> 3) & 0xF) as usize];
        let _ = writeln!(t, "csd_tran_speed=0x{tran:02X} ({} MHz maximo no modo atual)", unidade * mult / 10_000);
        let _ = writeln!(t, "csd_capacidade_mib={}", self.capacity_bytes >> 20);
        let _ = writeln!(t, "csd_capacidade_bytes={}", self.capacity_bytes);
        let _ = writeln!(t, "csd_bruto={csd:032X}");
        // ---- OCR (resposta do ACMD41)
        let _ = writeln!(t, "ocr=0x{:08X}", self.ocr);
        let _ = writeln!(t, "ocr_ccs={} ({})", (self.ocr >> 30) & 1, if self.ocr & (1 << 30) != 0 { "SDHC/SDXC, enderecamento por bloco" } else { "SDSC" });
        let _ = writeln!(t, "ocr_tensao=janela 2.7-3.6 V: {}", if self.ocr & 0x00FF_8000 == 0x00FF_8000 { "completa" } else { "parcial" });
        let _ = writeln!(t, "ocr_s18a={} (aceitaria 1.8 V/UHS-I; o driver nao pede a troca de tensao)", (self.ocr >> 24) & 1);
        // ---- SCR (ACMD51)
        let mut scr = [0u8; 8];
        let r = self.cmd(55, RESP_48, self.rca << 16).and_then(|_| self.le_bloco_curto(51, 0, &mut scr));
        match r {
            Ok(()) => {
                let b = |hi: u32, lo: u32| bits(&scr, hi, lo);
                let spec = b(59, 56);
                let versao = match (spec, b(47, 47), b(42, 42), b(41, 38)) {
                    (0, _, _, _) => "1.0/1.01",
                    (1, _, _, _) => "1.10",
                    (2, 0, _, _) => "2.00",
                    (2, 1, 0, _) => "3.0x",
                    (2, 1, 1, 0) => "4.xx",
                    (2, 1, 1, x) => if x == 1 { "5.xx" } else { "6.xx ou maior" },
                    _ => "?",
                };
                let _ = writeln!(t, "scr_bruto={:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}", scr[0], scr[1], scr[2], scr[3], scr[4], scr[5], scr[6], scr[7]);
                let _ = writeln!(t, "scr_versao_sd={versao}");
                let larg = b(51, 48);
                let _ = writeln!(t, "scr_larguras={}{}", if larg & 1 != 0 { "1 bit " } else { "" }, if larg & 4 != 0 { "4 bits" } else { "" });
                let cmds = b(35, 32);
                let _ = writeln!(t, "scr_comandos=CMD20(speed class){} CMD23(set block count){}", if cmds & 1 != 0 { " sim" } else { " nao" }, if cmds & 2 != 0 { " sim" } else { " nao" });
            }
            Err(e) => {
                let _ = writeln!(t, "scr_erro={e:?}");
            }
        }
        // ---- SD Status (ACMD13)
        let mut st = [0u8; 64];
        let r = self.cmd(55, RESP_48, self.rca << 16).and_then(|_| self.le_bloco_curto(13, 0, &mut st));
        match r {
            Ok(()) => {
                let b = |hi: u32, lo: u32| bits(&st, hi, lo);
                let sc = b(447, 440);
                let _ = writeln!(t, "status_largura_barramento={} bits", if b(511, 510) == 2 { 4 } else { 1 });
                let _ = writeln!(t, "status_speed_class={}", match sc { 0 => "nenhuma", 1 => "C2", 2 => "C4", 3 => "C6", 4 => "C10", _ => "?" });
                let uhs = b(399, 396);
                let _ = writeln!(t, "status_uhs_speed_grade={}", match uhs { 0 => "nenhum", 1 => "U1 (>=10 MB/s)", 3 => "U3 (>=30 MB/s)", _ => "?" });
                let vc = b(391, 384);
                let _ = writeln!(t, "status_video_class={}", if vc == 0 { String::from("nenhuma") } else { format!("V{vc}") });
                let ap = b(339, 336);
                let _ = writeln!(t, "status_app_perf_class={}", match ap { 0 => "nenhuma", 1 => "A1", 2 => "A2", _ => "?" });
                let _ = writeln!(t, "status_au_kib={}", au_kib(b(431, 428)));
                let _ = writeln!(t, "status_uhs_au_kib={}", au_kib(b(395, 392)));
                let _ = writeln!(t, "status_erase_size_au={}", b(423, 408));
                let _ = writeln!(t, "status_tipo_cartao=0x{:04X}", b(495, 480));
                let _ = writeln!(t, "status_bruto_hex={}", st.iter().take(24).fold(String::new(), |mut a, x| { let _ = write!(a, "{x:02X}"); a }));
            }
            Err(e) => {
                let _ = writeln!(t, "status_erro={e:?}");
            }
        }
        // ---- CMD6 em modo consulta (grupo 1 = velocidade de acesso): só LÊ o que o cartão suporta
        let mut sw = [0u8; 64];
        match self.le_bloco_curto(6, 0x00FF_FFFF, &mut sw) {
            Ok(()) => {
                let g1 = bits(&sw, 415, 400);
                let mut lista = String::new();
                for (bit, nome) in [(0, "SDR12/default"), (1, "SDR25/high-speed (50 MHz)"), (2, "SDR50"), (3, "SDR104"), (4, "DDR50")] {
                    if g1 & (1 << bit) != 0 {
                        lista.push_str(nome);
                        lista.push_str("; ");
                    }
                }
                let _ = writeln!(t, "cmd6_grupo1_suporta={lista}(bits 0x{g1:04X}; SDR50/SDR104/DDR50 so aparecem depois da troca para 1.8 V)");
                let _ = writeln!(t, "cmd6_corrente_max_ma={}", bits(&sw, 511, 496));
            }
            Err(e) => {
                let _ = writeln!(t, "cmd6_erro={e:?}");
            }
        }
        // ---- modo em uso
        let _ = writeln!(t, "clock_mhz={}.{:02}", self.clock_hz / 1_000_000, (self.clock_hz % 1_000_000) / 10_000);
        let _ = writeln!(t, "largura_barramento_em_uso={} bits", self.bus_bits);
        let _ = writeln!(t, "modo_em_uso=default speed (25 MHz, 3.3 V, polling, sem DMA)");
        let _ = writeln!(t, "sdhci_versao={}", self.version + 1);
        let _ = writeln!(t, "enderecamento={}", if self.block_addressing { "por bloco" } else { "por byte" });
        t
    }
}
