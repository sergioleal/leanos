//! Log append-only com CRC para presets/estado do usuário (veja docs/STORE.md).
//!
//! Duas metades (A/B) de `half` setores. Cada metade começa com um setor de CABEÇALHO
//! (época, numeração inicial, último seq exigido) seguido de REGISTROS alinhados a setor:
//!
//! ```text
//! registro: [magic "LREC"][crc][seq u64][época u32][vlen u32][klen u16][flags u16][pad u32] chave valor pad
//! ```
//!
//! Regras que garantem "puxar da tomada não corrompe":
//! * nunca se sobrescreve dado válido: um registro novo vai sempre depois do último;
//! * o registro só vale se o CRC (cabeçalho + chave + valor) confere, o seq é o esperado
//!   (consecutivo) e a época é a da metade; um registro rasgado simplesmente não existe;
//! * a compactação escreve os registros vivos na OUTRA metade e só depois grava o cabeçalho
//!   dela (que diz até que seq a cópia deve chegar); se algo faltar, a metade antiga vale.
//!
//! Só UMA thread (a dona do cartão) usa o `Log`: escritas serializadas por construção.

use crate::Error;
use crate::block::{BlockDev, SETOR};
use crate::crc::Crc32;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

const MAGIC_REG: [u8; 4] = *b"LREC";
const MAGIC_CAB: [u8; 4] = *b"LHED";
const REG_CAB: usize = 32;
/// Chave até 1 KiB.
pub const MAX_CHAVE: usize = 1024;
const F_APAGA: u16 = 1;

/// Onde um valor vivo está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Loc {
    lba: u64,
    klen: u16,
    vlen: u32,
}

/// Resultado da recuperação no boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recuperacao {
    /// Quantos registros válidos foram lidos.
    pub registros: u64,
    /// Havia lixo/registro rasgado/corrompido depois do último válido (foi ignorado).
    pub descartou_cauda: bool,
    /// Época da metade ativa.
    pub epoca: u64,
    /// 0 ou 1.
    pub metade: u8,
}

pub struct Log<D: BlockDev> {
    dev: D,
    inicio: u64,
    half: u64,
    ativa: u8,
    epoca: u64,
    /// Próximo setor livre (absoluto) na metade ativa.
    cursor: u64,
    prox_seq: u64,
    indice: BTreeMap<Vec<u8>, Loc>,
    pub info: Recuperacao,
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}
fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap())
}

fn setores(bytes: usize) -> u64 {
    bytes.div_ceil(SETOR) as u64
}

/// CRC do registro: tudo menos o campo crc (bytes 4..8).
fn crc_reg(dados: &[u8], total: usize) -> u32 {
    Crc32::new().update(&dados[0..4]).update(&dados[8..total]).finish()
}

fn codifica(seq: u64, epoca: u64, flags: u16, chave: &[u8], valor: &[u8]) -> Vec<u8> {
    let total = REG_CAB + chave.len() + valor.len();
    let mut v = alloc::vec![0u8; setores(total) as usize * SETOR];
    v[0..4].copy_from_slice(&MAGIC_REG);
    v[8..16].copy_from_slice(&seq.to_le_bytes());
    v[16..20].copy_from_slice(&(epoca as u32).to_le_bytes());
    v[20..24].copy_from_slice(&(valor.len() as u32).to_le_bytes());
    v[24..26].copy_from_slice(&(chave.len() as u16).to_le_bytes());
    v[26..28].copy_from_slice(&flags.to_le_bytes());
    v[REG_CAB..REG_CAB + chave.len()].copy_from_slice(chave);
    v[REG_CAB + chave.len()..total].copy_from_slice(valor);
    let c = crc_reg(&v, total);
    v[4..8].copy_from_slice(&c.to_le_bytes());
    v
}

fn codifica_cab(epoca: u64, base_seq: u64, exige_ate: u64) -> [u8; SETOR] {
    let mut s = [0u8; SETOR];
    s[0..4].copy_from_slice(&MAGIC_CAB);
    s[8..16].copy_from_slice(&epoca.to_le_bytes());
    s[16..24].copy_from_slice(&base_seq.to_le_bytes());
    s[24..32].copy_from_slice(&exige_ate.to_le_bytes());
    let c = Crc32::new().update(&s[0..4]).update(&s[8..32]).finish();
    s[4..8].copy_from_slice(&c.to_le_bytes());
    s
}

/// (época, base_seq, exige_ate) se o cabeçalho for válido.
fn decodifica_cab(s: &[u8; SETOR]) -> Option<(u64, u64, u64)> {
    if s[0..4] != MAGIC_CAB {
        return None;
    }
    let c = Crc32::new().update(&s[0..4]).update(&s[8..32]).finish();
    if c != u32_at(s, 4) {
        return None;
    }
    Some((u64_at(s, 8), u64_at(s, 16), u64_at(s, 24)))
}

/// Resultado da varredura de uma metade.
struct Varredura {
    indice: BTreeMap<Vec<u8>, Loc>,
    cursor: u64,
    prox_seq: u64,
    registros: u64,
    lixo: bool,
}

impl<D: BlockDev> Log<D> {
    /// Setores ocupados pelo log inteiro: `2 * half`.
    pub fn setores_total(half: u64) -> u64 {
        2 * half
    }

    /// Cria um log vazio (apaga o que houver nos cabeçalhos das duas metades).
    pub fn format(dev: &mut D, inicio: u64, half: u64) -> Result<(), Error> {
        if half < 8 {
            return Err(Error::Argumento);
        }
        dev.write(inicio + half, &[0u8; SETOR])?;
        dev.flush()?;
        dev.write(inicio, &codifica_cab(1, 1, 0))?;
        dev.flush()
    }

    fn varre(dev: &mut D, inicio_metade: u64, half: u64, epoca: u64, base_seq: u64) -> Result<Varredura, Error> {
        let fim = inicio_metade + half;
        let mut cur = inicio_metade + 1;
        let mut seq = base_seq;
        let mut indice: BTreeMap<Vec<u8>, Loc> = BTreeMap::new();
        let mut n = 0u64;
        let mut lixo = false;
        let mut s0 = [0u8; SETOR];
        while cur < fim {
            dev.read(cur, &mut s0)?;
            if s0[0..4] != MAGIC_REG {
                // Fim limpo se também não há "restos" plausíveis; não dá para distinguir de lixo
                // qualquer, então só marca lixo quando o setor não está zerado.
                lixo = s0.iter().any(|&b| b != 0);
                break;
            }
            let (rseq, rep) = (u64_at(&s0, 8), u32_at(&s0, 16));
            let (vlen, klen, flags) = (u32_at(&s0, 20) as usize, u16_at(&s0, 24) as usize, u16_at(&s0, 26));
            let total = REG_CAB + klen + vlen;
            let ns = setores(total);
            if klen == 0 || klen > MAX_CHAVE || ns > fim - cur || rep != epoca as u32 || rseq != seq {
                lixo = true;
                break;
            }
            let mut buf = alloc::vec![0u8; ns as usize * SETOR];
            buf[..SETOR].copy_from_slice(&s0);
            let mut ok = true;
            for i in 1..ns {
                let mut t = [0u8; SETOR];
                dev.read(cur + i, &mut t)?;
                buf[i as usize * SETOR..(i as usize + 1) * SETOR].copy_from_slice(&t);
            }
            if crc_reg(&buf, total) != u32_at(&buf, 4) {
                ok = false;
            }
            if !ok {
                lixo = true;
                break;
            }
            let chave = buf[REG_CAB..REG_CAB + klen].to_vec();
            if flags & F_APAGA != 0 {
                indice.remove(&chave);
            } else {
                indice.insert(chave, Loc { lba: cur, klen: klen as u16, vlen: vlen as u32 });
            }
            cur += ns;
            seq += 1;
            n += 1;
        }
        Ok(Varredura { indice, cursor: cur, prox_seq: seq, registros: n, lixo })
    }

    /// Abre e recupera. Escolhe a metade de maior época cujo cabeçalho vale E cuja cadeia de
    /// registros chega ao seq que o cabeçalho exige; senão cai para a outra.
    pub fn open(mut dev: D, inicio: u64, half: u64) -> Result<Self, Error> {
        let mut cands: Vec<(u64, u64, u64, u8)> = Vec::new(); // (época, base, exige, metade)
        for m in 0..2u8 {
            let mut s = [0u8; SETOR];
            dev.read(inicio + m as u64 * half, &mut s)?;
            if let Some((e, b, x)) = decodifica_cab(&s) {
                cands.push((e, b, x, m));
            }
        }
        cands.sort_by(|a, b| b.0.cmp(&a.0));
        for (epoca, base, exige, m) in cands {
            let v = Self::varre(&mut dev, inicio + m as u64 * half, half, epoca, base)?;
            // prox_seq - 1 = último seq lido; precisa ser >= exige (exige = base-1 se vazio).
            if v.prox_seq > exige {
                return Ok(Log {
                    dev,
                    inicio,
                    half,
                    ativa: m,
                    epoca,
                    cursor: v.cursor,
                    prox_seq: v.prox_seq,
                    indice: v.indice,
                    info: Recuperacao { registros: v.registros, descartou_cauda: v.lixo, epoca, metade: m },
                });
            }
        }
        Err(Error::Formato)
    }

    fn inicio_metade(&self, m: u8) -> u64 {
        self.inicio + m as u64 * self.half
    }

    /// Libera o dispositivo (testes simulam queda de energia reabrindo sobre ele).
    pub fn into_dev(self) -> D {
        self.dev
    }
    pub fn dev(&mut self) -> &mut D {
        &mut self.dev
    }

    /// Setores livres na metade ativa.
    pub fn livres(&self) -> u64 {
        self.inicio_metade(self.ativa) + self.half - self.cursor
    }
    pub fn len(&self) -> usize {
        self.indice.len()
    }
    pub fn is_empty(&self) -> bool {
        self.indice.is_empty()
    }
    pub fn proximo_seq(&self) -> u64 {
        self.prox_seq
    }
    pub fn contem(&self, chave: &[u8]) -> bool {
        self.indice.contains_key(chave)
    }
    /// Chaves vivas em ordem.
    pub fn chaves(&self) -> impl Iterator<Item = &[u8]> {
        self.indice.keys().map(|k| k.as_slice())
    }
    /// Chaves vivas com o prefixo dado.
    pub fn chaves_com_prefixo<'a>(&'a self, p: &'a [u8]) -> impl Iterator<Item = &'a [u8]> {
        self.indice.range(p.to_vec()..).map(|(k, _)| k.as_slice()).take_while(move |k| k.starts_with(p))
    }

    /// Lê o valor de `chave`. Recusa (Crc) se o setor foi corrompido depois de recuperado.
    pub fn get(&mut self, chave: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        let Some(&loc) = self.indice.get(chave) else { return Ok(None) };
        Ok(Some(Self::le_valor(&mut self.dev, loc)?))
    }

    fn le_valor(dev: &mut D, loc: Loc) -> Result<Vec<u8>, Error> {
        let total = REG_CAB + loc.klen as usize + loc.vlen as usize;
        let ns = setores(total) as usize;
        let mut buf = alloc::vec![0u8; ns * SETOR];
        for i in 0..ns {
            let mut t = [0u8; SETOR];
            dev.read(loc.lba + i as u64, &mut t)?;
            buf[i * SETOR..(i + 1) * SETOR].copy_from_slice(&t);
        }
        if buf[0..4] != MAGIC_REG || crc_reg(&buf, total) != u32_at(&buf, 4) {
            return Err(Error::Crc);
        }
        let o = REG_CAB + loc.klen as usize;
        Ok(buf[o..o + loc.vlen as usize].to_vec())
    }

    /// Grava (ou substitui) `chave`. Compacta sozinho se a metade acabou.
    pub fn put(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), Error> {
        self.anexa(chave, valor, 0)
    }

    /// Apaga `chave` (grava uma lápide).
    pub fn delete(&mut self, chave: &[u8]) -> Result<(), Error> {
        if !self.indice.contains_key(chave) {
            return Ok(());
        }
        self.anexa(chave, &[], F_APAGA)
    }

    fn anexa(&mut self, chave: &[u8], valor: &[u8], flags: u16) -> Result<(), Error> {
        if chave.is_empty() || chave.len() > MAX_CHAVE || valor.len() > u32::MAX as usize / 2 {
            return Err(Error::Argumento);
        }
        let ns = setores(REG_CAB + chave.len() + valor.len());
        if ns > self.livres() {
            self.compacta()?;
            if ns > self.livres() {
                return Err(Error::Cheio);
            }
        }
        let reg = codifica(self.prox_seq, self.epoca, flags, chave, valor);
        self.dev.write(self.cursor, &reg)?;
        self.dev.flush()?;
        if flags & F_APAGA != 0 {
            self.indice.remove(chave);
        } else {
            self.indice.insert(chave.to_vec(), Loc { lba: self.cursor, klen: chave.len() as u16, vlen: valor.len() as u32 });
        }
        self.cursor += ns;
        self.prox_seq += 1;
        Ok(())
    }

    /// Copia só os registros vivos para a outra metade (época + 1) e troca de metade.
    pub fn compacta(&mut self) -> Result<(), Error> {
        let alvo = 1 - self.ativa;
        let ini = self.inicio_metade(alvo);
        let epoca = self.epoca + 1;
        // Cabe? (pior caso, cada vivo reescrito com o mesmo tamanho).
        let mut precisa = 0u64;
        for (k, l) in &self.indice {
            precisa += setores(REG_CAB + k.len() + l.vlen as usize);
        }
        if precisa + 1 > self.half {
            return Err(Error::Cheio);
        }
        // 1. invalida o cabeçalho do alvo (a metade antiga continua valendo).
        self.dev.write(ini, &[0u8; SETOR])?;
        self.dev.flush()?;
        // 2. copia os vivos, em ordem de chave, com seq contínuo.
        let base_seq = self.prox_seq;
        let mut seq = base_seq;
        let mut cur = ini + 1;
        let mut novo: BTreeMap<Vec<u8>, Loc> = BTreeMap::new();
        let mut lote: Vec<u8> = Vec::new();
        let mut lote_lba = cur;
        let chaves: Vec<(Vec<u8>, Loc)> = self.indice.iter().map(|(k, l)| (k.clone(), *l)).collect();
        for (k, l) in chaves {
            let v = Self::le_valor(&mut self.dev, l)?;
            let reg = codifica(seq, epoca, 0, &k, &v);
            let ns = (reg.len() / SETOR) as u64;
            novo.insert(k.clone(), Loc { lba: cur, klen: k.len() as u16, vlen: v.len() as u32 });
            lote.extend_from_slice(&reg);
            cur += ns;
            seq += 1;
            if lote.len() >= 64 * SETOR {
                self.dev.write(lote_lba, &lote)?;
                lote.clear();
                lote_lba = cur;
            }
        }
        if !lote.is_empty() {
            self.dev.write(lote_lba, &lote)?;
        }
        self.dev.flush()?;
        // 3. só agora o cabeçalho: exige que a cadeia chegue a seq-1.
        self.dev.write(ini, &codifica_cab(epoca, base_seq, seq - 1))?;
        self.dev.flush()?;
        self.ativa = alvo;
        self.epoca = epoca;
        self.cursor = cur;
        self.prox_seq = seq;
        self.indice = novo;
        Ok(())
    }
}
