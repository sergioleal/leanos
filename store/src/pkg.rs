//! Pacote SOMENTE LEITURA: biblioteca de amps (.nbn), IRs, ícones e presets de fábrica,
//! montado no PC e carregado inteiro na RAM. Leitura sem alocar e sem trava (o buffer é
//! imutável depois de carregado: qualquer núcleo lê ao mesmo tempo).
//!
//! Layout (tudo little-endian; detalhes em docs/STORE.md):
//! ```text
//! [cabeçalho 4096 B][índice: n * 32 B][tabela de nomes][pad][dados, cada blob alinhado a 4096]
//! ```

use crate::Error;
use crate::crc::crc32;

pub const MAGIC: [u8; 4] = *b"LPKG";
pub const VERSAO: u32 = 1;
pub const CAB_LEN: usize = 4096;
pub const ENTRADA_LEN: usize = 32;
/// Alinhamento dos blobs (bom para DMA/NEON e para ler do cartão em setores inteiros).
pub const ALINHA: usize = 4096;

/// Tipos de blob (só informativo; o leitor não depende disso).
pub mod kind {
    pub const BLOB: u16 = 0;
    pub const NAM: u16 = 1;
    pub const IR: u16 = 2;
    pub const ICONE: u16 = 3;
    pub const PRESET: u16 = 4;
}

/// Uma entrada do índice.
#[derive(Debug, Clone, Copy)]
pub struct Entrada<'a> {
    pub nome: &'a str,
    pub kind: u16,
    pub dados: &'a [u8],
    crc: u32,
}

impl Entrada<'_> {
    pub fn crc_ok(&self) -> bool {
        crc32(self.dados) == self.crc
    }
}

/// Pacote já validado (cabeçalho, índice e limites). Os CRCs dos blobs são conferidos sob demanda.
#[derive(Clone, Copy)]
pub struct Package<'a> {
    buf: &'a [u8],
    count: usize,
    index_off: usize,
    str_off: usize,
    total: usize,
}

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap())
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

/// Lê só o cabeçalho (4096 B) e devolve o tamanho total: o carregador usa isto para saber
/// quantos setores ler do cartão.
pub fn total_len(cab: &[u8]) -> Result<u64, Error> {
    if cab.len() < 64 || cab[0..4] != MAGIC {
        return Err(Error::Formato);
    }
    if u32_at(cab, 4) != VERSAO {
        return Err(Error::Formato);
    }
    if crc32(&cab[0..60]) != u32_at(cab, 60) {
        return Err(Error::Crc);
    }
    Ok(u64_at(cab, 48))
}

impl<'a> Package<'a> {
    /// Valida e abre o pacote em `buf` (que pode ter bytes a mais depois do fim).
    pub fn parse(buf: &'a [u8]) -> Result<Self, Error> {
        let total = total_len(buf)?;
        if total < CAB_LEN as u64 || total > buf.len() as u64 {
            return Err(Error::Limites);
        }
        let count = u32_at(buf, 8) as usize;
        let index_off = u64_at(buf, 16);
        let str_off = u64_at(buf, 24);
        let str_len = u64_at(buf, 32);
        let data_off = u64_at(buf, 40);
        // Faixas dentro do arquivo, na ordem esperada e sem estouro.
        let idx_fim = index_off.checked_add(count as u64 * ENTRADA_LEN as u64).ok_or(Error::Limites)?;
        let str_fim = str_off.checked_add(str_len).ok_or(Error::Limites)?;
        if index_off < CAB_LEN as u64 || idx_fim > str_off || str_fim > data_off || data_off > total {
            return Err(Error::Limites);
        }
        let (index_off, str_off, str_len) = (index_off as usize, str_off as usize, str_len as usize);
        // CRC do índice + nomes (região contígua index_off..str_fim).
        if crc32(&buf[index_off..str_off + str_len]) != u32_at(buf, 56) {
            return Err(Error::Crc);
        }
        let p = Package { buf, count, index_off, str_off, total: total as usize };
        for i in 0..count {
            let o = index_off + i * ENTRADA_LEN;
            let (no, nl) = (u32_at(buf, o) as usize, u16_at(buf, o + 4) as usize);
            let (doff, dlen) = (u64_at(buf, o + 8), u64_at(buf, o + 16));
            if no.checked_add(nl).ok_or(Error::Limites)? > str_len {
                return Err(Error::Limites);
            }
            if core::str::from_utf8(&buf[str_off + no..str_off + no + nl]).is_err() {
                return Err(Error::Formato);
            }
            let fim = doff.checked_add(dlen).ok_or(Error::Limites)?;
            if doff < data_off || fim > total {
                return Err(Error::Limites);
            }
        }
        Ok(p)
    }

    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    /// Tamanho total do pacote em bytes.
    pub fn total(&self) -> usize {
        self.total
    }

    /// Entrada `i` (0..len), em ordem alfabética de nome.
    pub fn entrada(&self, i: usize) -> Option<Entrada<'a>> {
        if i >= self.count {
            return None;
        }
        let b = self.buf;
        let o = self.index_off + i * ENTRADA_LEN;
        let (no, nl) = (u32_at(b, o) as usize, u16_at(b, o + 4) as usize);
        let (doff, dlen) = (u64_at(b, o + 8) as usize, u64_at(b, o + 16) as usize);
        // Já validado em `parse`: from_utf8 não falha e as faixas cabem.
        let nome = core::str::from_utf8(&b[self.str_off + no..self.str_off + no + nl]).ok()?;
        Some(Entrada { nome, kind: u16_at(b, o + 6), dados: &b[doff..doff + dlen], crc: u32_at(b, o + 24) })
    }

    pub fn iter(&self) -> impl Iterator<Item = Entrada<'a>> + '_ {
        (0..self.count).filter_map(move |i| self.entrada(i))
    }

    /// Busca binária por nome exato (O(log n), sem alocar).
    pub fn get(&self, nome: &str) -> Option<Entrada<'a>> {
        let (mut lo, mut hi) = (0usize, self.count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let e = self.entrada(mid)?;
            match e.nome.as_bytes().cmp(nome.as_bytes()) {
                core::cmp::Ordering::Equal => return Some(e),
                core::cmp::Ordering::Less => lo = mid + 1,
                core::cmp::Ordering::Greater => hi = mid,
            }
        }
        None
    }

    /// Confere o CRC de todos os blobs (e a ordem do índice). Lê o pacote inteiro: use no
    /// boot só se o orçamento permitir (veja docs/STORE.md), ou em segundo plano.
    pub fn verify(&self) -> Result<(), Error> {
        let mut ant: Option<&str> = None;
        for e in self.iter() {
            if let Some(a) = ant {
                if a.as_bytes() >= e.nome.as_bytes() {
                    return Err(Error::Formato);
                }
            }
            if !e.crc_ok() {
                return Err(Error::Crc);
            }
            ant = Some(e.nome);
        }
        Ok(())
    }
}

/// Construtor do pacote (usado pela ferramenta do PC).
#[cfg(feature = "alloc")]
pub mod build {
    use super::*;
    use alloc::string::String;
    use alloc::vec::Vec;

    #[derive(Default)]
    pub struct Builder {
        itens: Vec<(String, u16, Vec<u8>)>,
    }

    fn alinha(v: &mut Vec<u8>, a: usize) {
        while v.len() % a != 0 {
            v.push(0);
        }
    }

    impl Builder {
        pub fn new() -> Self {
            Self::default()
        }
        /// Adiciona um blob. Nome = caminho relativo com `/`, em UTF-8, até 65535 bytes.
        pub fn add(&mut self, nome: &str, kind: u16, dados: Vec<u8>) -> Result<(), Error> {
            if nome.is_empty() || nome.len() > u16::MAX as usize {
                return Err(Error::Argumento);
            }
            if self.itens.iter().any(|i| i.0 == nome) {
                return Err(Error::Argumento);
            }
            self.itens.push((nome.into(), kind, dados));
            Ok(())
        }
        pub fn len(&self) -> usize {
            self.itens.len()
        }
        pub fn is_empty(&self) -> bool {
            self.itens.is_empty()
        }

        /// Gera os bytes do pacote (determinístico: mesma entrada, mesmos bytes).
        pub fn build(mut self) -> Vec<u8> {
            self.itens.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            let n = self.itens.len();
            let mut nomes: Vec<u8> = Vec::new();
            let mut name_pos = Vec::new();
            for it in &self.itens {
                name_pos.push(nomes.len() as u32);
                nomes.extend_from_slice(it.0.as_bytes());
            }
            let index_off = CAB_LEN;
            let str_off = index_off + n * ENTRADA_LEN;
            let data_off = (str_off + nomes.len()).div_ceil(ALINHA) * ALINHA;
            // Posição de cada blob.
            let mut pos = data_off;
            let mut offs = Vec::new();
            for it in &self.itens {
                offs.push(pos);
                pos = (pos + it.2.len()).div_ceil(ALINHA) * ALINHA;
            }
            let total = if n == 0 { data_off } else { offs[n - 1] + self.itens[n - 1].2.len() };
            let mut out: Vec<u8> = alloc::vec![0u8; CAB_LEN];
            for (i, it) in self.itens.iter().enumerate() {
                out.extend_from_slice(&name_pos[i].to_le_bytes());
                out.extend_from_slice(&(it.0.len() as u16).to_le_bytes());
                out.extend_from_slice(&it.1.to_le_bytes());
                out.extend_from_slice(&(offs[i] as u64).to_le_bytes());
                out.extend_from_slice(&(it.2.len() as u64).to_le_bytes());
                out.extend_from_slice(&crc32(&it.2).to_le_bytes());
                out.extend_from_slice(&0u32.to_le_bytes());
            }
            out.extend_from_slice(&nomes);
            let index_crc = crc32(&out[index_off..]);
            alinha(&mut out, ALINHA);
            for (i, it) in self.itens.iter().enumerate() {
                debug_assert_eq!(out.len(), offs[i]);
                out.extend_from_slice(&it.2);
                if i + 1 < n {
                    alinha(&mut out, ALINHA);
                }
            }
            if n == 0 {
                out.truncate(data_off);
            }
            debug_assert_eq!(out.len(), total);
            out[0..4].copy_from_slice(&MAGIC);
            out[4..8].copy_from_slice(&VERSAO.to_le_bytes());
            out[8..12].copy_from_slice(&(n as u32).to_le_bytes());
            out[16..24].copy_from_slice(&(index_off as u64).to_le_bytes());
            out[24..32].copy_from_slice(&(str_off as u64).to_le_bytes());
            out[32..40].copy_from_slice(&(nomes.len() as u64).to_le_bytes());
            out[40..48].copy_from_slice(&(data_off as u64).to_le_bytes());
            out[48..56].copy_from_slice(&(total as u64).to_le_bytes());
            out[56..60].copy_from_slice(&index_crc.to_le_bytes());
            let hc = crc32(&out[0..60]);
            out[60..64].copy_from_slice(&hc.to_le_bytes());
            out
        }
    }

    /// Classifica pelo nome do arquivo.
    pub fn kind_por_nome(nome: &str) -> u16 {
        let l = nome.to_ascii_lowercase();
        if l.ends_with(".nbn") || l.ends_with(".nam") {
            kind::NAM
        } else if l.ends_with(".wav") {
            kind::IR
        } else if l.ends_with(".png") || l.ends_with(".bmp") || l.ends_with(".raw") {
            kind::ICONE
        } else if l.ends_with(".vstb") {
            kind::PRESET
        } else {
            kind::BLOB
        }
    }

    /// Monta o pacote a partir de uma pasta (recursivo; nomes com `/`).
    #[cfg(feature = "std")]
    pub fn from_dir(raiz: &std::path::Path) -> std::io::Result<Vec<u8>> {
        fn anda(dir: &std::path::Path, prefixo: &str, b: &mut Builder) -> std::io::Result<()> {
            let mut es: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
            es.sort_by_key(|e| e.file_name());
            for e in es {
                let nome = e.file_name().to_string_lossy().into_owned();
                let rel = if prefixo.is_empty() { nome.clone() } else { std::format!("{prefixo}/{nome}") };
                if e.file_type()?.is_dir() {
                    anda(&e.path(), &rel, b)?;
                } else {
                    let dados = std::fs::read(e.path())?;
                    b.add(&rel, kind_por_nome(&rel), dados)
                        .map_err(|_| std::io::Error::other(std::format!("nome inválido ou repetido: {rel}")))?;
                }
            }
            Ok(())
        }
        let mut b = Builder::new();
        anda(raiz, "", &mut b)?;
        Ok(b.build())
    }
}
