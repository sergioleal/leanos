//! Região crua do cartão: superbloco + pacote (somente leitura) + log A/B.
//!
//! ```text
//! setor 0 da região : superbloco (magic, versão, tamanhos, CRC)
//! 1 .. 1+P          : área do pacote (P setores; o pacote pode ser menor)
//! 1+P .. 1+P+H      : log, metade A (H setores)
//! 1+P+H .. 1+P+2H   : log, metade B
//! ```
//! Todos os endereços são `u64`: serve para cartões de 2 TB (o log tem tamanho fixo, então o
//! boot não depende do tamanho do cartão).

use crate::Error;
use crate::block::{BlockDev, SETOR};
use crate::crc::crc32;
use crate::pkg;
use alloc::vec::Vec;

const MAGIC: [u8; 4] = *b"LSTR";
const VERSAO: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// LBA do superbloco (início da região/partição).
    pub inicio: u64,
    pub regiao_setores: u64,
    pub pkg_lba: u64,
    pub pkg_setores: u64,
    pub log_lba: u64,
    pub log_half: u64,
}

impl Layout {
    fn calcula(inicio: u64, regiao: u64, pkg_setores: u64, half: u64) -> Result<Layout, Error> {
        let usado = 1u64
            .checked_add(pkg_setores)
            .and_then(|v| v.checked_add(half.checked_mul(2)?))
            .ok_or(Error::Argumento)?;
        if half < 8 || usado > regiao {
            return Err(Error::Argumento);
        }
        Ok(Layout { inicio, regiao_setores: regiao, pkg_lba: inicio + 1, pkg_setores, log_lba: inicio + 1 + pkg_setores, log_half: half })
    }

    /// Só calcula o layout, sem gravar (modo --dry da ferramenta).
    pub fn format_plan(inicio: u64, regiao: u64, pkg_setores: u64, half: u64) -> Result<Layout, Error> {
        Self::calcula(inicio, regiao, pkg_setores, half)
    }

    /// Grava o superbloco (a ferramenta do PC/instalador chama isto uma vez).
    pub fn format<D: BlockDev>(dev: &mut D, inicio: u64, regiao: u64, pkg_setores: u64, half: u64) -> Result<Layout, Error> {
        let l = Self::calcula(inicio, regiao, pkg_setores, half)?;
        let mut s = [0u8; SETOR];
        s[0..4].copy_from_slice(&MAGIC);
        s[4..8].copy_from_slice(&VERSAO.to_le_bytes());
        s[8..16].copy_from_slice(&regiao.to_le_bytes());
        s[16..24].copy_from_slice(&pkg_setores.to_le_bytes());
        s[24..32].copy_from_slice(&half.to_le_bytes());
        let c = crc32(&s[0..32]);
        s[32..36].copy_from_slice(&c.to_le_bytes());
        dev.write(inicio, &s)?;
        dev.flush()?;
        Ok(l)
    }

    /// Lê e valida o superbloco em `inicio`.
    pub fn read<D: BlockDev>(dev: &mut D, inicio: u64) -> Result<Layout, Error> {
        let mut s = [0u8; SETOR];
        dev.read(inicio, &mut s)?;
        if s[0..4] != MAGIC || u32::from_le_bytes(s[4..8].try_into().unwrap()) != VERSAO {
            return Err(Error::Formato);
        }
        if crc32(&s[0..32]) != u32::from_le_bytes(s[32..36].try_into().unwrap()) {
            return Err(Error::Crc);
        }
        let r = |o: usize| u64::from_le_bytes(s[o..o + 8].try_into().unwrap());
        Self::calcula(inicio, r(8), r(16), r(24))
    }

    /// Tamanho do pacote gravado na área (lê só o cabeçalho). `Err` = sem pacote válido.
    pub fn tamanho_pacote<D: BlockDev>(&self, dev: &mut D) -> Result<u64, Error> {
        let mut cab = [0u8; pkg::CAB_LEN];
        for i in 0..(pkg::CAB_LEN / SETOR) {
            let mut t = [0u8; SETOR];
            dev.read(self.pkg_lba + i as u64, &mut t)?;
            cab[i * SETOR..(i + 1) * SETOR].copy_from_slice(&t);
        }
        let total = pkg::total_len(&cab)?;
        if total.div_ceil(SETOR as u64) > self.pkg_setores {
            return Err(Error::Limites);
        }
        Ok(total)
    }

    /// Lê o pacote para `dest` (`dest.len()` = `tamanho_pacote`), sem alocar: o kernel passa um
    /// buffer próprio (alinhado a 4096, em páginas físicas, fora do heap).
    pub fn le_pacote<D: BlockDev>(&self, dev: &mut D, dest: &mut [u8]) -> Result<(), Error> {
        // Em pedaços de 128 setores (64 KiB) por `read_many`; a sobra (< 512 B) vai por um setor.
        const PEDACO: usize = 128 * SETOR;
        let inteiros = dest.len() / SETOR * SETOR;
        let mut lba = self.pkg_lba;
        for parte in dest[..inteiros].chunks_mut(PEDACO) {
            dev.read_many(lba, parte)?;
            lba += (parte.len() / SETOR) as u64;
        }
        if inteiros < dest.len() {
            let mut t = [0u8; SETOR];
            dev.read(lba, &mut t)?;
            let resto = dest.len() - inteiros;
            dest[inteiros..].copy_from_slice(&t[..resto]);
        }
        Ok(())
    }

    /// Carrega o pacote inteiro para um `Vec` (ferramentas e testes).
    pub fn carrega_pacote<D: BlockDev>(&self, dev: &mut D) -> Result<Vec<u8>, Error> {
        let total = self.tamanho_pacote(dev)? as usize;
        let mut buf = alloc::vec![0u8; total];
        self.le_pacote(dev, &mut buf)?;
        Ok(buf)
    }

    /// Grava o pacote na área (ferramenta do PC). Invalida o cabeçalho antigo primeiro e
    /// grava o cabeçalho por último: queda no meio deixa "sem pacote", nunca um pacote pela metade.
    pub fn grava_pacote<D: BlockDev>(&self, dev: &mut D, bytes: &[u8]) -> Result<(), Error> {
        let ns = (bytes.len() as u64).div_ceil(SETOR as u64);
        if ns > self.pkg_setores || bytes.len() < pkg::CAB_LEN {
            return Err(Error::Cheio);
        }
        dev.write(self.pkg_lba, &[0u8; SETOR])?;
        dev.flush()?;
        let mut v = bytes.to_vec();
        v.resize(ns as usize * SETOR, 0);
        if v.len() > pkg::CAB_LEN {
            dev.write(self.pkg_lba + (pkg::CAB_LEN / SETOR) as u64, &v[pkg::CAB_LEN..])?;
            dev.flush()?;
        }
        dev.write(self.pkg_lba, &v[..pkg::CAB_LEN])?;
        dev.flush()
    }
}

/// Procura no setor 0 (MBR) a primeira partição de tipo 0xDA (dados crus do LeanOS).
/// Devolve (LBA inicial, setores). MBR guarda ambos em 32 bits: vale até 2 TiB.
pub fn acha_particao(mbr: &[u8]) -> Option<(u64, u64)> {
    if mbr.len() < SETOR || mbr[510] != 0x55 || mbr[511] != 0xAA {
        return None;
    }
    (0..4).map(|i| 446 + i * 16).find(|&e| mbr[e + 4] == 0xDA).map(|e| {
        let u = |o: usize| u32::from_le_bytes(mbr[e + o..e + o + 4].try_into().unwrap()) as u64;
        (u(8), u(12))
    })
}
