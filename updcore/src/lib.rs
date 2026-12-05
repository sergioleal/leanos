//! Nucleo da atualizacao pela nuvem (docs/UPDATE.md). `no_std`, sem heap, testavel no PC:
//! `cargo test --manifest-path updcore/Cargo.toml`.
//!
//! - [`Sha256`]: hash incremental (o app confere cada arquivo baixado enquanto o grava);
//! - [`Manifest`]: le o `manifest.txt` publicado por `scripts/pkg_publish.py`;
//! - [`verify_manifest`]: confere a assinatura Ed25519 (chave publica embutida no app);
//! - [`parse_head`]: cabecalho de resposta HTTP/1.x (status e Content-Length).
#![no_std]

pub mod ab;
pub mod status;

// ------------------------------------------------------------------ SHA-256
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
    0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
    0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 incremental.
#[derive(Clone)]
pub struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    n: usize,
    total: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub const fn new() -> Self {
        Sha256 {
            h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19],
            buf: [0; 64],
            n: 0,
            total: 0,
        }
    }

    fn block(&mut self, b: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut bb, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & bb) ^ (a & c) ^ (bb & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = bb;
            bb = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in self.h.iter_mut().zip([a, bb, c, d, e, f, g, h]) {
            *x = x.wrapping_add(y);
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total += data.len() as u64;
        if self.n > 0 {
            let take = (64 - self.n).min(data.len());
            self.buf[self.n..self.n + take].copy_from_slice(&data[..take]);
            self.n += take;
            data = &data[take..];
            if self.n == 64 {
                let b = self.buf;
                self.block(&b);
                self.n = 0;
            }
        }
        while data.len() >= 64 {
            let mut b = [0u8; 64];
            b.copy_from_slice(&data[..64]);
            self.block(&b);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.n = data.len();
        }
    }

    pub fn finish(mut self) -> [u8; 32] {
        let bits = self.total * 8;
        let mut pad = [0u8; 72];
        pad[0] = 0x80;
        let padlen = if self.n < 56 { 56 - self.n } else { 120 - self.n };
        pad[padlen..padlen + 8].copy_from_slice(&bits.to_be_bytes());
        let total = self.total;
        self.update(&pad[..padlen + 8]);
        self.total = total;
        let mut out = [0u8; 32];
        for (i, v) in self.h.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut s = Sha256::new();
    s.update(data);
    s.finish()
}

// ------------------------------------------------------------------ hexa
pub fn hex_decode<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim().as_bytes();
    if s.len() != 2 * N {
        return None;
    }
    let nib = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = nib(s[2 * i])? << 4 | nib(s[2 * i + 1])?;
    }
    Some(out)
}

// ------------------------------------------------------------------ assinatura
/// Confere a assinatura Ed25519 (`sig_hex`, 64 bytes em hexa) do texto do manifesto com a chave publica (`pub_hex`, 32 bytes).
pub fn verify_manifest(manifest: &[u8], sig_hex: &str, pub_hex: &str) -> bool {
    let (Some(sig), Some(pk)) = (hex_decode::<64>(sig_hex), hex_decode::<32>(pub_hex)) else {
        return false;
    };
    let Ok(pk) = ed25519_compact::PublicKey::from_slice(&pk) else { return false };
    let Ok(sig) = ed25519_compact::Signature::from_slice(&sig) else { return false };
    pk.verify(manifest, &sig).is_ok()
}

// ------------------------------------------------------------------ manifesto
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub sha: [u8; 32],
    pub size: u64,
    pub path: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct Manifest<'a> {
    text: &'a str,
    pub pacote: u32,
    pub commit: &'a str,
    pub count: usize,
}

impl<'a> Manifest<'a> {
    /// Le o cabecalho (`leanos-pkg 1`, `pacote N`, `commit X`, `arquivos N`). Confira a ASSINATURA antes de confiar no resultado.
    pub fn parse(text: &'a str) -> Result<Self, &'static str> {
        let mut lines = text.lines();
        if lines.next() != Some("leanos-pkg 1") {
            return Err("manifesto: formato desconhecido");
        }
        let (mut pacote, mut commit, mut count) = (None, "?", None);
        for l in lines {
            if let Some(v) = l.strip_prefix("pacote ") {
                pacote = v.trim().parse().ok();
            } else if let Some(v) = l.strip_prefix("commit ") {
                commit = v.trim();
            } else if let Some(v) = l.strip_prefix("arquivos ") {
                count = v.trim().parse().ok();
            } else if l.starts_with("arquivo ") {
                break;
            }
        }
        let m = Manifest { text, pacote: pacote.ok_or("manifesto: sem numero de pacote")?, commit, count: count.ok_or("manifesto: sem contagem")? };
        let n = m.entries().count();
        if n != m.count {
            return Err("manifesto: contagem de arquivos nao confere");
        }
        for e in m.entries() {
            let e = e?;
            if !safe_path(e.path) {
                return Err("manifesto: caminho inseguro");
            }
            if proibido(e.path) {
                return Err("manifesto: lista modelo/IR (nao distribuidos): recusado");
            }
            if !sistema(e.path) {
                return Err("manifesto: entrada fora da lista do sistema (a nuvem nao mexe em dados): recusado");
            }
        }
        Ok(m)
    }

    pub fn entries(&self) -> impl Iterator<Item = Result<Entry<'a>, &'static str>> + 'a {
        self.text.lines().filter(|l| l.starts_with("arquivo ")).map(|l| {
            let mut p = l["arquivo ".len()..].splitn(3, ' ');
            let sha = hex_decode::<32>(p.next().ok_or("linha")?).ok_or("manifesto: hash invalido")?;
            let size = p.next().and_then(|s| s.parse().ok()).ok_or("manifesto: tamanho invalido")?;
            let path = p.next().ok_or("manifesto: sem caminho")?;
            Ok(Entry { sha, size, path })
        })
    }
}

/// Caminho relativo seguro: sem `..`, sem barra inicial/dupla, sem `\`, sem espaco, ate 200 bytes. (O caminho do
/// pacote e sempre minusculo no cartao, mas aceitamos o que o `sd-stage` gerar; so barramos o que escapa da pasta.)
pub fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 200
        && !p.starts_with('/')
        && !p.contains("//")
        && !p.contains('\\')
        && !p.contains(' ')
        && p.bytes().all(|b| (0x21..0x7f).contains(&b))
        && p.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

/// LICENCAS: o LeanOS nao distribui modelos NAM nem respostas ao impulso (cada pessoa traz os seus). O app `update` nunca
/// baixa um arquivo assim, mesmo que um manifesto assinado o listasse. Mesma regra do `scripts/pkg_publish.py`.
pub fn proibido(path: &str) -> bool {
    let mut partes = path.split('/').map(|s| s.as_bytes());
    let primeira = partes.next().unwrap_or(&[]);
    let eq = |a: &[u8], b: &str| a.eq_ignore_ascii_case(b.as_bytes());
    if eq(primeira, "pb") {
        return true;
    }
    let nome = path.rsplit('/').next().unwrap_or("");
    let pastas = path.rsplit_once('/').map_or("", |x| x.0);
    if pastas.split('/').any(|d| d.eq_ignore_ascii_case("models") || d.eq_ignore_ascii_case("ir")) {
        return true;
    }
    match nome.rsplit_once('.') {
        Some((_, ext)) => ["nbn", "nbi", "nam", "wav", "zip"].iter().any(|e| ext.eq_ignore_ascii_case(e)),
        None => false,
    }
}

/// SO O SISTEMA (decisao do usuario): a nuvem atualiza apenas o LeanOS e NUNCA mexe em dados (/dados, /state, modelos, IR,
/// presets, pacotes e arquivos do usuario, o Linux preservado no cartao). LISTA DE PERMISSAO: qualquer entrada do manifesto
/// fora dela e recusada, mesmo assinada. Mesma regra do `scripts/pkg_publish.py` (`sistema`). Caminhos em minusculas, exatos.
pub fn sistema(path: &str) -> bool {
    if proibido(path) || !safe_path(path) {
        return false;
    }
    if matches!(path, "leanos.img" | "leanos-rig.img" | "config.txt" | "pacote.txt" | "leiame.txt" | "testes.sh") {
        return true;
    }
    let mut it = path.split('/');
    let (a, b, c) = (it.next(), it.next(), it.next());
    match (a, b, c) {
        (Some("bin" | "lib"), Some(_), None) => true,
        (Some("plugins"), Some(n), None) => n.len() > 4 && n.ends_with(".plg"),
        (Some("testes"), Some(_), _) => true,
        _ => false,
    }
}

// ------------------------------------------------------------------ relatorio de problema (privacidade)
/// Escritor em buffer fixo (trunca em vez de falhar). `as_str` devolve o que coube.
pub struct BufW<'a> {
    b: &'a mut [u8],
    pub n: usize,
}

impl<'a> BufW<'a> {
    pub fn new(b: &'a mut [u8]) -> Self {
        BufW { b, n: 0 }
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
}

impl core::fmt::Write for BufW<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for ch in s.chars() {
            let mut t = [0u8; 4];
            let e = ch.encode_utf8(&mut t).as_bytes();
            if self.n + e.len() > self.b.len() {
                break;
            }
            self.b[self.n..self.n + e.len()].copy_from_slice(e);
            self.n += e.len();
        }
        Ok(())
    }
}

fn contem_ci(h: &str, agulha: &str) -> bool {
    let (h, a) = (h.as_bytes(), agulha.as_bytes());
    h.len() >= a.len() && h.windows(a.len()).any(|w| w.eq_ignore_ascii_case(a))
}

/// `true` se a linha nao pode entrar num relatorio: fala de /dados ou /state, ou de numero de serie.
pub fn linha_proibida(l: &str) -> bool {
    contem_ci(l, "/dados") || contem_ci(l, "/state") || contem_ci(l, "serial") || contem_ci(l, "serie") || contem_ci(l, "s/n")
}

/// Classifica uma sequencia de [0-9a-fA-F:.]: MAC (6 pares com `:`) ou IPv4 (4 numeros com `.`).
fn identificador(tok: &str) -> Option<&'static str> {
    let b = tok.as_bytes();
    if b.len() == 17 && b.iter().enumerate().all(|(i, &c)| if i % 3 == 2 { c == b':' } else { c.is_ascii_hexdigit() }) {
        return Some("<mac>");
    }
    let mut n = 0;
    for p in tok.split('.') {
        n += 1;
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    (n == 4).then_some("<ip>")
}

/// Copia `texto` para `w` sem as linhas proibidas e com MAC e IPv4 trocados por `<mac>`/`<ip>`. Cada linha termina em `\n`.
pub fn redigir(texto: &str, w: &mut impl core::fmt::Write) {
    for l in texto.lines() {
        if linha_proibida(l) {
            continue;
        }
        let mut resto = l;
        while !resto.is_empty() {
            let fim_normal = resto.find(|c: char| c.is_ascii_hexdigit() || c == ':' || c == '.').unwrap_or(resto.len());
            let _ = w.write_str(&resto[..fim_normal]);
            resto = &resto[fim_normal..];
            let fim = resto.find(|c: char| !(c.is_ascii_hexdigit() || c == ':' || c == '.')).unwrap_or(resto.len());
            let tok = &resto[..fim];
            // o ponto final de uma frase nao faz parte do endereco
            let t = tok.trim_end_matches(['.', ':']);
            match identificador(t) {
                Some(r) => {
                    let _ = w.write_str(r);
                    let _ = w.write_str(&tok[t.len()..]);
                }
                None => {
                    let _ = w.write_str(tok);
                }
            }
            resto = &resto[fim..];
        }
        let _ = w.write_char('\n');
    }
}

/// Limpa uma nota digitada pela pessoa: so caracteres imprimiveis, ate `max` bytes, MAC/IP trocados.
pub fn limpar_nota(n: &str, max: usize, w: &mut impl core::fmt::Write) {
    let mut tmp = [0u8; 400];
    let mut b = BufW::new(&mut tmp[..max.min(400)]);
    for c in n.chars() {
        let _ = b.write_char(if c.is_control() { ' ' } else { c });
    }
    let s = b.as_str();
    let mut bw2 = [0u8; 440];
    let mut o = BufW::new(&mut bw2);
    redigir(s, &mut o);
    let _ = w.write_str(o.as_str().trim_end());
}

use core::fmt::Write as _;

/// Numero do pacote em `/pacote.txt` (`pacote #0136`); 0 se nao der para ler.
pub fn pacote_instalado(pacote_txt: &str) -> u32 {
    pacote_txt.lines().next().and_then(|l| l.strip_prefix("pacote #")).and_then(|v| v.split(|c: char| !c.is_ascii_digit()).next()).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// Escreve o hash em hexa minusculo em `out` (64 bytes) e devolve o texto.
pub fn hex_encode<'b>(h: &[u8; 32], out: &'b mut [u8; 64]) -> &'b str {
    const D: &[u8; 16] = b"0123456789abcdef";
    for (i, b) in h.iter().enumerate() {
        out[2 * i] = D[(b >> 4) as usize];
        out[2 * i + 1] = D[(b & 15) as usize];
    }
    core::str::from_utf8(out).unwrap()
}

// ------------------------------------------------------------------ HTTP
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    pub content_length: Option<u64>,
    /// Posicao do primeiro byte do corpo em `buf`.
    pub body_at: usize,
}

/// Le o cabecalho de uma resposta HTTP. `None` se `buf` ainda nao tem o fim do cabecalho (`\r\n\r\n`) ou nao e HTTP.
pub fn parse_head(buf: &[u8]) -> Option<Head> {
    let end = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = core::str::from_utf8(&buf[..end]).ok()?;
    let mut lines = head.split("\r\n");
    let first = lines.next()?;
    let mut p = first.split(' ');
    if !p.next()?.starts_with("HTTP/1.") {
        return None;
    }
    let status = p.next()?.parse().ok()?;
    let mut content_length = None;
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().ok();
            }
        }
    }
    Some(Head { status, content_length, body_at: end + 4 })
}

// ------------------------------------------------------------------ retorno de logs (canal de retorno, docs/UPDATE.md)
/// HMAC-SHA256 (RFC 2104) de `msg` com `chave`.
pub fn hmac_sha256(chave: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if chave.len() > 64 {
        k[..32].copy_from_slice(&sha256(chave));
    } else {
        k[..chave.len()].copy_from_slice(chave);
    }
    let (mut ip, mut op) = ([0x36u8; 64], [0x5cu8; 64]);
    for i in 0..64 {
        ip[i] ^= k[i];
        op[i] ^= k[i];
    }
    let mut a = Sha256::new();
    a.update(&ip);
    a.update(msg);
    let interno = a.finish();
    let mut b = Sha256::new();
    b.update(&op);
    b.update(&interno);
    b.finish()
}

/// `true` se `nome` pode ser enviado ao canal de retorno: so resultados de teste em texto (`.txt`/`.log`), minusculo, sem caminho;
/// nunca modelos, IR, chaves nem /state.
pub fn retorno_nome_ok(nome: &str) -> bool {
    let b = nome.as_bytes();
    let ext = nome.ends_with(".txt") || nome.ends_with(".log");
    ext && (1..=48).contains(&b.len())
        && b.iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'.' | b'-'))
        && !nome.starts_with('.')
        && !["nbn", "wav", "key", "cfg", "bin", "img"].iter().any(|x| nome.contains(&alloc_dot(x)[..]))
}

fn alloc_dot(x: &str) -> BufStr {
    let mut s = BufStr { b: [0; 8], n: 0 };
    s.b[0] = b'.';
    s.b[1..1 + x.len()].copy_from_slice(x.as_bytes());
    s.n = 1 + x.len();
    s
}

struct BufStr {
    b: [u8; 8],
    n: usize,
}

impl core::ops::Deref for BufStr {
    type Target = str;
    fn deref(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
}

/// `true` se a linha identifica a rede ou a pessoa (SSID, hostname, senha, chave) ou fala de modelo/IR: nao sai do Pi.
pub fn linha_privada(l: &str) -> bool {
    ["ssid", "hostname", "host name", "psk", "passw", "senha", "secret", "token", ".nbn", ".wav", "retorno.key", "update.pub", "nome do host"]
        .iter()
        .any(|k| contem_ci(l, k))
}

/// Filtro do retorno: `redigir` (sem /dados, /state, serial; MAC e IP trocados) e sem as linhas privadas.
pub fn filtrar_retorno(texto: &str, w: &mut impl core::fmt::Write) {
    for l in texto.lines() {
        if linha_privada(l) {
            continue;
        }
        let mut tmp = [0u8; 600];
        let mut b = BufW::new(&mut tmp);
        redigir(l, &mut b);
        let _ = w.write_str(b.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hexs(h: [u8; 32]) -> std::string::String {
        let mut b = [0u8; 64];
        std::string::String::from(hex_encode(&h, &mut b))
    }
    extern crate std;

    #[test]
    fn sha256_vetores() {
        assert_eq!(hexs(sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hexs(sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            hexs(sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sha256_incremental_igual_ao_inteiro() {
        let dados: std::vec::Vec<u8> = (0..1000u32).map(|i| (i * 7 + 3) as u8).collect();
        let inteiro = sha256(&dados);
        for passo in [1usize, 3, 55, 56, 63, 64, 65, 200] {
            let mut s = Sha256::new();
            for c in dados.chunks(passo) {
                s.update(c);
            }
            assert_eq!(s.finish(), inteiro, "passo {passo}");
        }
        // um milhao de 'a' (vetor padrao)
        let mut s = Sha256::new();
        for _ in 0..10000 {
            s.update(&[b'a'; 100]);
        }
        assert_eq!(hexs(s.finish()), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    const MAN: &str = include_str!("../tests/fixture/manifest.txt");
    const SIG: &str = include_str!("../tests/fixture/manifest.sig");
    const PUB: &str = include_str!("../tests/fixture/pub.txt");

    #[test]
    fn manifesto_assinado_confere_e_adulterado_nao() {
        assert!(verify_manifest(MAN.as_bytes(), SIG, PUB));
        let mut ruim = std::string::String::from(MAN);
        ruim = ruim.replace("pacote 7", "pacote 8");
        assert!(!verify_manifest(ruim.as_bytes(), SIG, PUB));
        assert!(!verify_manifest(MAN.as_bytes(), &SIG.replace('a', "b"), PUB));
        assert!(!verify_manifest(MAN.as_bytes(), SIG, "00"));
    }

    #[test]
    fn manifesto_le_os_arquivos() {
        let m = Manifest::parse(MAN).unwrap();
        assert_eq!(m.pacote, 7);
        assert_eq!(m.count, 2);
        let v: std::vec::Vec<_> = m.entries().map(|e| e.unwrap()).collect();
        assert_eq!(v[0].path, "bin/cat");
        assert_eq!(v[0].size, 3);
        assert_eq!(v[0].sha, sha256(b"abc"));
        assert_eq!(v[1].path, "leanos.img");
    }

    #[test]
    fn caminhos_inseguros() {
        for p in ["../x", "/etc/x", "a//b", "a/../b", "a\\b", "a b", "", "a/", "./a"] {
            assert!(!safe_path(p), "{p}");
        }
        assert!(safe_path("bin/cat") && safe_path("testes/rig_dsp_ganho/teste.sh") && safe_path("leanos.img"));
        let ruim = "leanos-pkg 1\npacote 1\ncommit x\narquivos 1\narquivo ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad 3 ../fora\n";
        assert!(Manifest::parse(ruim).is_err());
        let contagem = "leanos-pkg 1\npacote 1\ncommit x\narquivos 2\narquivo ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad 3 a\n";
        assert!(Manifest::parse(contagem).is_err());
    }

    #[test]
    fn modelos_e_irs_nunca_sao_aceitos() {
        for p in ["jcm800.nbn", "cab.nbi", "x/y.NAM", "a/b.wav", "models/nam/x.zip", "pb/rig.txt", "rig/ir/cab.nbi", "rig/models/mesa.nbn", "X/IR/y.bin", "o.ZIP"] {
            assert!(proibido(p), "{p}");
            let m = std::format!(
                "leanos-pkg 1\npacote 1\ncommit x\narquivos 1\narquivo ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad 3 {p}\n"
            );
            assert!(Manifest::parse(&m).is_err(), "{p}");
        }
        for p in ["leanos.img", "bin/rig", "plugins/gain.plg", "rig/rig.txt", "testes/rig/teste.sh", "irmao/x.txt", "bin/zip"] {
            assert!(!proibido(p), "{p}");
        }
    }

    fn manifesto_com(p: &str) -> std::string::String {
        std::format!("leanos-pkg 1\npacote 1\ncommit x\narquivos 1\narquivo ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad 3 {p}\n")
    }

    #[test]
    fn so_o_sistema_lista_de_permissao() {
        // dados, estado, Linux preservado, arquivos do usuario e tudo fora da lista: recusado (mesmo assinado)
        for p in [
            "dados/testes/rig/resultado.txt", "dados/x", "state/rig.bin", "rig/rig.txt", "rig.cfg.exemplo", "carga.sh", "lead.sh",
            "autostart", "update.cfg", "init.sh", "start4.elf", "bcm2712-rpi-500.dtb", "config-linux.txt", "cmdline.txt",
            "kernel_2712.img", "overlays/x.dtbo", "linux/vmlinuz", "meus/arquivos.txt", "bin/sub/x", "lib/a/b", "plugins/x.txt",
            "plugins/.plg", "plugins/sub/x.plg", "BIN/cat", "Leanos.img", "testes", "bin",
        ] {
            assert!(!sistema(p), "{p} deveria ser recusado");
            assert!(Manifest::parse(&manifesto_com(p)).is_err(), "{p} deveria ser recusado pelo manifesto");
        }
        for p in [
            "leanos.img", "leanos-rig.img", "config.txt", "pacote.txt", "leiame.txt", "testes.sh", "bin/rig", "bin/update", "lib/net",
            "plugins/gain.plg", "testes/lista.txt", "testes/rig/teste.sh", "testes/rig_dsp_ganho/teste.sh",
        ] {
            assert!(sistema(p), "{p} deveria ser aceito");
            assert!(Manifest::parse(&manifesto_com(p)).is_ok(), "{p} deveria passar no manifesto");
        }
        // modelos continuam fora mesmo em pastas do sistema
        assert!(!sistema("bin/x.nbn") && !sistema("testes/models/a.txt") && !sistema("plugins/a.nam"));
    }

    #[test]
    fn relatorio_nao_vaza_identificadores() {
        let log = "boot ok\nDHCP: 192.168.1.50/24 gw 192.168.1.1.\nmac=dc:a6:32:12:ab:cd phy ok\nmontou /dados com 10 GB\n\
                   lendo /STATE/rig.bin\nSerial number: 10000000abcd\nnumero de serie 77\nversao 1.2.3 do usb 0xdead\nip 10.0.2.15\n";
        let mut buf = [0u8; 1024];
        let mut w = BufW::new(&mut buf);
        redigir(log, &mut w);
        let s = w.as_str();
        assert!(s.contains("boot ok\n"));
        assert!(s.contains("DHCP: <ip>/24 gw <ip>.\n"), "{s}");
        assert!(s.contains("mac=<mac> phy ok\n"), "{s}");
        assert!(s.contains("ip <ip>\n"));
        assert!(s.contains("versao 1.2.3 do usb 0xdead\n"), "{s}"); // 3 numeros e hexa nao sao IP nem MAC
        for ruim in ["/dados", "/STATE", "Serial", "serie", "192.168", "dc:a6", "10.0.2"] {
            assert!(!s.contains(ruim), "vazou {ruim}: {s}");
        }
        let mut b2 = [0u8; 300];
        let mut w2 = BufW::new(&mut b2);
        limpar_nota("ola\x07 meu pc 10.0.0.9", 200, &mut w2);
        assert_eq!(w2.as_str(), "ola  meu pc <ip>");
    }

    /// C-01: o resultado gravado em ultimo.txt nao pode citar /dados (a linha seria descartada do relatorio).
    #[test]
    fn ultimo_update_sobrevive_ao_filtro() {
        let ok = "RESULTADO update: pacote #0001 baixado e conferido no staging (o cartao NAO foi alterado; a troca e a fase 3)
";
        let mut buf = [0u8; 300];
        let mut w = BufW::new(&mut buf);
        limpar_nota(ok, 280, &mut w);
        assert!(w.as_str().contains("pacote #0001 baixado e conferido no staging"), "{:?}", w.as_str());
        assert!(!linha_proibida(ok));
        assert!(linha_proibida("conferido em /dados/update"));
    }

    #[test]
    fn pacote_e_http() {
        assert_eq!(pacote_instalado("pacote #0136\nmontado: x"), 136);
        assert_eq!(pacote_instalado("pacote #TESTE commit abc"), 0);
        assert_eq!(pacote_instalado(""), 0);
        let r = b"HTTP/1.0 200 OK\r\nServer: x\r\ncontent-length: 12\r\n\r\nhello";
        assert_eq!(parse_head(r), Some(Head { status: 200, content_length: Some(12), body_at: r.len() - 5 }));
        assert_eq!(parse_head(b"HTTP/1.1 404 Not Found\r\n\r\n").unwrap().status, 404);
        assert_eq!(parse_head(b"HTTP/1.0 200 OK\r\nContent-Le"), None);
        assert_eq!(parse_head(b"SSH-2.0-x\r\n\r\n"), None);
    }
    #[test]
    fn retorno_hmac_e_filtro() {
        // RFC 4231, caso 2
        let h = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        let mut o = [0u8; 64];
        assert_eq!(hex_encode(&h, &mut o), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
        assert!(retorno_nome_ok("resultado.txt") && retorno_nome_ok("progresso-acum.txt") && retorno_nome_ok("dmesg_1.log"));
        for ruim in ["", "../x.txt", "a/b.txt", "Resultado.txt", "modelo.nbn", "x.nbn.txt", "retorno.key", "ir.wav.log", ".oculto.txt", "a.bin"] {
            assert!(!retorno_nome_ok(ruim), "{ruim}");
        }
        let mut buf = [0u8; 400];
        let mut w = BufW::new(&mut buf);
        filtrar_retorno("ok linha
SSID=minharede
hostname pi500
carregou /dados/modelos/a.nbn
mac dc:a6:32:01:02:03 ip 10.0.0.5
fim
", &mut w);
        assert_eq!(w.as_str(), "ok linha
mac <mac> ip <ip>
fim
");
    }
}
