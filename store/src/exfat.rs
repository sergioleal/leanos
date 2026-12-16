//! Driver exFAT (no_std + alloc), sobre o trait `BlockDev` de 512 B: monta, lista, lê, cria,
//! apaga, renomeia e cria pastas. É o formato da partição de DADOS do cartão (o Windows formata
//! exFAT em qualquer tamanho, até 2 TB, e a partição aparece com letra de unidade).
//!
//! O que cobre (exFAT revisão 1.0, setor de 512 B, uma FAT):
//! * nomes longos (UTF-16); comparação de nomes EXATA (case sensitive, regra do LeanOS: `Leia.txt` e `leia.txt`
//!   são arquivos diferentes). A tabela up-case do volume só entra no hash do nome, que o formato exige;
//! * arquivos contíguos (NoFatChain) e fragmentados (cadeia na FAT);
//! * bitmap de alocação lido/gravado por setor (nada de carregar 64 MB na RAM);
//! * escrita na ordem segura: dados, depois FAT/bitmap, e por último as entradas do diretório
//!   (queda de energia no meio deixa o arquivo novo "inexistente", mas o volume continua montável).
//!
//! NÃO faz: journal (TexFAT), 2 FATs, setor diferente de 512 B, flag de volume sujo, atributos
//! além de pasta/somente-leitura, timestamps reais (grava uma data fixa: o Pi 500 não tem RTC).
//!
//! Limitação conhecida: o exFAT não tem rename atômico. `renomear` grava o nome novo e só depois
//! apaga o velho; uma queda entre os dois deixa os DOIS nomes apontando para os mesmos dados.
//! Apagar um deles nessa situação libera clusters ainda usados pelo outro: rode um fsck (a ferramenta
//! do PC/Windows `chkdsk`) se a energia cair durante uma renomeação.

use crate::Error;
use crate::block::{BlockDev, SETOR};
use alloc::string::String;
use alloc::vec::Vec;

const FIM: u32 = 0xFFFF_FFF8;
const RUIM: u32 = 0xFFFF_FFF7;
const ATTR_DIR: u16 = 0x10;
/// 2026-11-29 12:00:00 em formato DOS (sem RTC, todo arquivo novo leva esta data).
const DATA_FIXA: u32 = ((2026 - 1980) << 25) | (11 << 21) | (29 << 16) | (12 << 11);

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap())
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

/// Onde começa um diretório (e quanto ocupa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dir {
    pub primeiro: u32,
    pub sem_fat: bool,
    /// Bytes de dados (só para `sem_fat`; com cadeia a FAT manda).
    pub tam: u64,
    pub raiz: bool,
}

/// Uma entrada de diretório (arquivo ou pasta).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub nome: String,
    pub dir: bool,
    pub tam: u64,
    pub valido: u64,
    pub primeiro: u32,
    pub sem_fat: bool,
    pub attr: u16,
    /// Diretório onde está e posição (em entradas de 32 B) do conjunto: p/ atualizar/apagar.
    pub pai: Dir,
    pub idx: usize,
    pub nsec: u8,
}

impl Entrada {
    /// Este diretório visto como `Dir` (para listar o que tem dentro).
    pub fn como_dir(&self) -> Dir {
        Dir { primeiro: self.primeiro, sem_fat: self.sem_fat, tam: self.tam, raiz: false }
    }
}

/// Arquivo em criação por etapas (`comecar`/`escrever_pedaco`/`concluir`/`abortar`).
pub struct NovoArquivo {
    /// Caminho (sem a barra inicial) e número escolhido por `comecar_numerado`.
    pub caminho: String,
    pub numero: u32,
    pub tam: u64,
    pub escrito: u64,
    clusters: Vec<u32>,
    sem_fat: bool,
}

pub struct ExFat<D: BlockDev> {
    dev: D,
    base: u64,
    spc_shift: u32,
    fat_off: u64,
    heap_off: u64,
    clusters: u32,
    raiz: u32,
    label: String,
    /// Clusters do bitmap de alocação, na ordem.
    bitmap: Vec<u32>,
    upcase: Vec<u16>,
    dica: u32,
    /// Clusters livres (mantido em cache: `uso()` não varre o bitmap, que num cartão de 2 TB são 2 MB).
    livres: u64,
    /// Última busca por caminho (arquivo aberto): evita reler o diretório (um cluster inteiro, 32 KiB num
    /// cartão de 29 GB) a cada leitura por faixa. Zerado por QUALQUER escrita.
    busca: Option<(String, Entrada)>,
    /// Último setor da FAT lido (lba absoluto): cadeias fragmentadas leem 1 setor da FAT a cada 128 clusters.
    fat_setor: Option<(u64, [u8; SETOR])>,
    /// Posição na cadeia de um arquivo fragmentado: (primeiro cluster, índice, cluster do índice).
    cursor: Option<(u32, u64, u32)>,
}

fn tem_nome_hash(nome_up: &[u16]) -> u16 {
    let mut h: u16 = 0;
    for &c in nome_up {
        for b in c.to_le_bytes() {
            h = (h << 15 | h >> 1).wrapping_add(b as u16);
        }
    }
    h
}

fn checksum_conjunto(c: &[u8]) -> u16 {
    let mut s: u16 = 0;
    for (i, &b) in c.iter().enumerate() {
        if i == 2 || i == 3 {
            continue;
        }
        s = (s << 15 | s >> 1).wrapping_add(b as u16);
    }
    s
}

impl<D: BlockDev> ExFat<D> {
    pub fn into_dev(self) -> D {
        self.dev
    }
    pub fn dev(&mut self) -> &mut D {
        &mut self.dev
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn bytes_por_cluster(&self) -> u64 {
        (SETOR as u64) << self.spc_shift
    }

    /// Monta o volume cujo setor de boot está em `base` (LBA absoluto).
    pub fn mount(mut dev: D, base: u64) -> Result<Self, Error> {
        let mut s = [0u8; SETOR];
        dev.read(base, &mut s)?;
        if &s[3..11] != b"EXFAT   " || s[510] != 0x55 || s[511] != 0xAA {
            return Err(Error::Formato);
        }
        if s[108] != 9 || s[110] != 1 || (s[109] as u32) > 25 {
            return Err(Error::Formato); // só setor de 512 B e uma FAT
        }
        let mut v = ExFat {
            dev,
            base,
            spc_shift: s[109] as u32,
            fat_off: u32_at(&s, 80) as u64,
            heap_off: u32_at(&s, 88) as u64,
            clusters: u32_at(&s, 92),
            raiz: u32_at(&s, 96),
            label: String::new(),
            bitmap: Vec::new(),
            upcase: Vec::new(),
            dica: 2,
            livres: 0,
            busca: None,
            fat_setor: None,
            cursor: None,
        };
        // Procura no diretório raiz o bitmap (0x81), a tabela up-case (0x82) e o rótulo (0x83).
        let raiz = v.dir_raiz();
        let bytes = v.dir_bytes(&raiz)?;
        let (mut bm, mut uc) = ((0u32, 0u64), (0u32, 0u64));
        for e in bytes.chunks_exact(32) {
            match e[0] {
                0x00 => break,
                0x81 => bm = (u32_at(e, 20), u64_at(e, 24)),
                0x82 => uc = (u32_at(e, 20), u64_at(e, 24)),
                0x83 => {
                    let n = (e[1] as usize).min(11);
                    let u: Vec<u16> = (0..n).map(|i| u16_at(e, 2 + i * 2)).collect();
                    v.label = String::from_utf16_lossy(&u);
                }
                _ => {}
            }
        }
        if bm.0 < 2 || bm.1 == 0 {
            return Err(Error::Formato);
        }
        // Bitmap: cadeia na FAT; se a FAT não a descreve (entrada 0), é contígua.
        let cb = v.bytes_por_cluster();
        let n = bm.1.div_ceil(cb) as u32;
        let contiguo = v.fat_get(bm.0)? == 0;
        let mut c = bm.0;
        for i in 0..n {
            v.bitmap.push(c);
            if i + 1 < n {
                c = if contiguo { c + 1 } else { v.proximo(c, false)?.ok_or(Error::Formato)? };
            }
        }
        v.livres = v.recontar_livres()?;
        // Tabela up-case: a comprimida tem 0xFFFF seguido de uma contagem de iguais.
        if uc.0 >= 2 && uc.1 > 0 {
            let raw = v.le_cadeia(uc.0, false, uc.1)?;
            let mut i = 0;
            let mut t: Vec<u16> = Vec::new();
            while i + 1 < raw.len() {
                let x = u16_at(&raw, i);
                i += 2;
                if x == 0xFFFF && i + 1 < raw.len() {
                    let skip = u16_at(&raw, i) as usize;
                    i += 2;
                    for _ in 0..skip {
                        t.push(t.len() as u16);
                    }
                } else {
                    t.push(x);
                }
            }
            v.upcase = t;
        }
        Ok(v)
    }

    /// Esquece as buscas guardadas (toda escrita chama isto antes de mexer no volume).
    fn invalida(&mut self) {
        self.busca = None;
        self.cursor = None;
    }

    fn up(&self, c: u16) -> u16 {
        if let Some(&u) = self.upcase.get(c as usize) {
            u
        } else if (b'a' as u16..=b'z' as u16).contains(&c) {
            c - 32
        } else {
            c
        }
    }

    fn up_str(&self, n: &str) -> Vec<u16> {
        n.encode_utf16().map(|c| self.up(c)).collect()
    }

    pub fn dir_raiz(&mut self) -> Dir {
        Dir { primeiro: self.raiz, sem_fat: false, tam: 0, raiz: true }
    }

    // ------------------------------------------------------------------ FAT e clusters

    fn lba_cluster(&self, c: u32) -> u64 {
        self.base + self.heap_off + (((c - 2) as u64) << self.spc_shift)
    }

    fn fat_get(&mut self, c: u32) -> Result<u32, Error> {
        let lba = self.base + self.fat_off + (c as u64 * 4) / SETOR as u64;
        if let Some((l, s)) = &self.fat_setor {
            if *l == lba {
                return Ok(u32_at(s, (c as usize * 4) % SETOR));
            }
        }
        let mut s = [0u8; SETOR];
        self.dev.read(lba, &mut s)?;
        let v = u32_at(&s, (c as usize * 4) % SETOR);
        self.fat_setor = Some((lba, s));
        Ok(v)
    }

    fn fat_set(&mut self, c: u32, v: u32) -> Result<(), Error> {
        let lba = self.base + self.fat_off + (c as u64 * 4) / SETOR as u64;
        let mut s = [0u8; SETOR];
        self.dev.read(lba, &mut s)?;
        let o = (c as usize * 4) % SETOR;
        s[o..o + 4].copy_from_slice(&v.to_le_bytes());
        self.fat_setor = Some((lba, s));
        self.cursor = None;
        self.dev.write(lba, &s)
    }

    /// Próximo cluster da cadeia (`None` = fim).
    fn proximo(&mut self, c: u32, sem_fat: bool) -> Result<Option<u32>, Error> {
        if sem_fat {
            return Ok(Some(c + 1));
        }
        let n = self.fat_get(c)?;
        if n >= FIM {
            Ok(None)
        } else if n == RUIM || n < 2 || n > self.clusters + 1 {
            Err(Error::Formato)
        } else {
            Ok(Some(n))
        }
    }

    /// Lê `len` bytes a partir do cluster `primeiro`.
    fn le_cadeia(&mut self, primeiro: u32, sem_fat: bool, len: u64) -> Result<Vec<u8>, Error> {
        let cb = self.bytes_por_cluster();
        // Alocacao que falha vira erro (nao panico do kernel): o heap e fragmentavel.
        let mut out: Vec<u8> = Vec::new();
        out.try_reserve_exact(len as usize).map_err(|_| Error::Cheio)?;
        out.resize(len as usize, 0);
        let (mut c, mut pos) = (primeiro, 0usize);
        while pos < out.len() {
            let n = (cb as usize).min(out.len() - pos);
            let ns = n.div_ceil(SETOR);
            // Lê o cluster (ou o pedaço necessário) em setores inteiros.
            let mut tmp = alloc::vec![0u8; ns * SETOR];
            self.dev.read_many(self.lba_cluster(c), &mut tmp)?;
            out[pos..pos + n].copy_from_slice(&tmp[..n]);
            pos += n;
            if pos < out.len() {
                c = self.proximo(c, sem_fat)?.ok_or(Error::Formato)?;
            }
        }
        Ok(out)
    }

    /// Todos os bytes de um diretório.
    fn dir_bytes(&mut self, d: &Dir) -> Result<Vec<u8>, Error> {
        if d.sem_fat {
            return self.le_cadeia(d.primeiro, true, d.tam);
        }
        // Com cadeia: segue a FAT até o fim.
        let mut n = 1u64;
        let mut c = d.primeiro;
        while let Some(p) = self.proximo(c, false)? {
            c = p;
            n += 1;
            if n > self.clusters as u64 {
                return Err(Error::Formato);
            }
        }
        self.le_cadeia(d.primeiro, false, n * self.bytes_por_cluster())
    }

    /// Cluster que guarda o byte `desloc` de uma cadeia.
    fn cluster_do_byte(&mut self, primeiro: u32, sem_fat: bool, desloc: u64) -> Result<u32, Error> {
        let k = desloc / self.bytes_por_cluster();
        if sem_fat {
            return Ok(primeiro + k as u32);
        }
        // Continua de onde a leitura anterior parou (leitura sequencial por faixa).
        let (mut c, mut i) = match self.cursor {
            Some((p, idx, cl)) if p == primeiro && idx <= k => (cl, idx),
            _ => (primeiro, 0),
        };
        while i < k {
            c = self.proximo(c, false)?.ok_or(Error::Formato)?;
            i += 1;
        }
        self.cursor = Some((primeiro, k, c));
        Ok(c)
    }

    /// Grava `dados` no diretório a partir do byte `desloc`, setor por setor (lê-modifica-grava).
    fn escreve_em_dir(&mut self, d: &Dir, desloc: u64, dados: &[u8]) -> Result<(), Error> {
        let cb = self.bytes_por_cluster();
        let mut pos = 0usize;
        while pos < dados.len() {
            let off = desloc + pos as u64;
            let c = self.cluster_do_byte(d.primeiro, d.sem_fat, off)?;
            let dentro = off % cb;
            let lba = self.lba_cluster(c) + dentro / SETOR as u64;
            let em_setor = (dentro % SETOR as u64) as usize;
            let n = (SETOR - em_setor).min(dados.len() - pos);
            let mut s = [0u8; SETOR];
            self.dev.read(lba, &mut s)?;
            s[em_setor..em_setor + n].copy_from_slice(&dados[pos..pos + n]);
            self.dev.write(lba, &s)?;
            pos += n;
        }
        Ok(())
    }

    // ------------------------------------------------------------------ bitmap de alocação

    fn bitmap_lba(&self, byte: u64) -> (u64, usize) {
        let cb = self.bytes_por_cluster();
        let c = self.bitmap[(byte / cb) as usize];
        let dentro = byte % cb;
        (self.lba_cluster(c) + dentro / SETOR as u64, (dentro % SETOR as u64) as usize)
    }

    fn bitmap_marca(&mut self, primeiro: u32, n: u32, valor: bool) -> Result<(), Error> {
        let mut atual: Option<(u64, [u8; SETOR])> = None;
        for c in primeiro..primeiro + n {
            let bit = (c - 2) as u64;
            let (lba, o) = self.bitmap_lba(bit / 8);
            if atual.as_ref().map(|a| a.0) != Some(lba) {
                if let Some((l, s)) = atual.take() {
                    self.dev.write(l, &s)?;
                }
                let mut s = [0u8; SETOR];
                self.dev.read(lba, &mut s)?;
                atual = Some((lba, s));
            }
            let s = &mut atual.as_mut().unwrap().1;
            let antes = s[o] & (1 << (bit % 8)) != 0;
            if valor {
                s[o] |= 1 << (bit % 8);
                if !antes {
                    self.livres -= 1;
                }
            } else {
                s[o] &= !(1 << (bit % 8));
                if antes {
                    self.livres += 1;
                }
            }
        }
        if let Some((l, s)) = atual {
            self.dev.write(l, &s)?;
        }
        Ok(())
    }

    fn bitmap_livre(&mut self, c: u32) -> Result<bool, Error> {
        let bit = (c - 2) as u64;
        let (lba, o) = self.bitmap_lba(bit / 8);
        let mut s = [0u8; SETOR];
        self.dev.read(lba, &mut s)?;
        Ok(s[o] & (1 << (bit % 8)) == 0)
    }

    /// Procura `n` clusters livres seguidos, a partir da dica (e volta ao começo uma vez).
    fn acha_corrida(&mut self, n: u32) -> Result<Option<u32>, Error> {
        let total = self.clusters;
        for (ini, fim) in [(self.dica.clamp(2, total + 1), total + 2), (2, self.dica.clamp(2, total + 1) + n)] {
            let (mut inicio, mut len) = (0u32, 0u32);
            let mut c = ini;
            let mut s = [0u8; SETOR];
            let mut lba_atual = u64::MAX;
            while c < fim.min(total + 2) {
                let bit = (c - 2) as u64;
                let (lba, o) = self.bitmap_lba(bit / 8);
                if lba != lba_atual {
                    self.dev.read(lba, &mut s)?;
                    lba_atual = lba;
                }
                if s[o] & (1 << (bit % 8)) == 0 {
                    if len == 0 {
                        inicio = c;
                    }
                    len += 1;
                    if len == n {
                        return Ok(Some(inicio));
                    }
                } else {
                    len = 0;
                }
                c += 1;
            }
        }
        Ok(None)
    }

    /// (clusters livres, clusters totais). Usa o cache: não lê o cartão.
    pub fn uso(&mut self) -> Result<(u64, u64), Error> {
        Ok((self.livres, self.clusters as u64))
    }

    /// Conta os clusters livres lendo o bitmap (por cluster do bitmap, em leituras grandes) e atualiza o cache.
    pub fn recontar_livres(&mut self) -> Result<u64, Error> {
        let cb = self.bytes_por_cluster() as usize;
        let mut restantes = self.clusters as u64; // bits válidos
        let mut livres = 0u64;
        let mut buf = alloc::vec![0u8; cb];
        for k in 0..self.bitmap.len() {
            if restantes == 0 {
                break;
            }
            self.dev.read_many(self.lba_cluster(self.bitmap[k]), &mut buf)?;
            let bits_aqui = restantes.min(cb as u64 * 8);
            let inteiros = (bits_aqui / 8) as usize;
            for &b in &buf[..inteiros] {
                livres += b.count_zeros() as u64;
            }
            for bit in 0..(bits_aqui % 8) {
                if buf[inteiros] & (1 << bit) == 0 {
                    livres += 1;
                }
            }
            restantes -= bits_aqui;
        }
        self.livres = livres;
        Ok(livres)
    }

    /// Clusters de uma entrada, em ordem (para fsck e ferramentas).
    pub fn clusters_de(&mut self, e: &Entrada) -> Result<Vec<u32>, Error> {
        if e.primeiro < 2 {
            return Ok(Vec::new());
        }
        let n = e.tam.div_ceil(self.bytes_por_cluster()).max(1);
        let mut v = Vec::new();
        let mut c = e.primeiro;
        for k in 0..n {
            v.push(c);
            if k + 1 < n {
                c = self.proximo(c, e.sem_fat)?.ok_or(Error::Formato)?;
            }
        }
        Ok(v)
    }

    /// Clusters de um diretório (a raiz inclusive).
    pub fn clusters_do_dir(&mut self, d: &Dir) -> Result<Vec<u32>, Error> {
        let mut v = alloc::vec![d.primeiro];
        if d.sem_fat {
            let n = (d.tam / self.bytes_por_cluster()).max(1) as u32;
            return Ok((0..n).map(|k| d.primeiro + k).collect());
        }
        let mut c = d.primeiro;
        while let Some(p) = self.proximo(c, false)? {
            v.push(p);
            c = p;
        }
        Ok(v)
    }

    /// O cluster está livre no bitmap?
    pub fn cluster_livre(&mut self, c: u32) -> Result<bool, Error> {
        self.bitmap_livre(c)
    }

    // ------------------------------------------------------------------ leitura

    /// Lê as entradas de um diretório.
    pub fn ler_dir(&mut self, d: &Dir) -> Result<Vec<Entrada>, Error> {
        let bytes = self.dir_bytes(d)?;
        let mut out = Vec::new();
        let n = bytes.len() / 32;
        let mut i = 0;
        while i < n {
            let e = &bytes[i * 32..i * 32 + 32];
            if e[0] == 0 {
                break;
            }
            if e[0] != 0x85 {
                i += 1;
                continue;
            }
            let nsec = e[1] as usize;
            if nsec < 2 || i + nsec >= n {
                break;
            }
            let st = &bytes[(i + 1) * 32..(i + 2) * 32];
            // Conjunto rasgado (queda de energia no meio da gravação) ou corrompido: o checksum
            // não bate; é como se não existisse. Pula as entradas dele.
            if st[0] != 0xC0 || checksum_conjunto(&bytes[i * 32..(i + nsec + 1) * 32]) != u16_at(e, 2) {
                i += nsec + 1;
                continue;
            }
            let nlen = st[3] as usize;
            let mut nome16: Vec<u16> = Vec::new();
            for k in 0..nsec - 1 {
                let f = &bytes[(i + 2 + k) * 32..(i + 3 + k) * 32];
                if f[0] != 0xC1 {
                    break;
                }
                for j in 0..15 {
                    if nome16.len() < nlen {
                        nome16.push(u16_at(f, 2 + j * 2));
                    }
                }
            }
            let attr = u16_at(e, 4);
            out.push(Entrada {
                nome: String::from_utf16_lossy(&nome16),
                dir: attr & ATTR_DIR != 0,
                tam: u64_at(st, 24),
                valido: u64_at(st, 8),
                primeiro: u32_at(st, 20),
                sem_fat: st[1] & 2 != 0,
                attr,
                pai: *d,
                idx: i,
                nsec: nsec as u8,
            });
            i += nsec + 1;
        }
        Ok(out)
    }

    fn acha_em(&mut self, d: &Dir, nome: &str) -> Result<Option<Entrada>, Error> {
        // Comparação exata (case sensitive). Atenção: o Windows trata nomes que só diferem na caixa como o
        // MESMO nome; no Pi use sempre minúsculas para o cartão ficar coerente nos dois lados.
        Ok(self.ler_dir(d)?.into_iter().find(|e| e.nome == nome))
    }

    /// Resolve um caminho ("/A/B/arquivo"). `None` = não existe; o caminho vazio é a raiz.
    pub fn buscar(&mut self, caminho: &str) -> Result<Option<Entrada>, Error> {
        if let Some((c, e)) = &self.busca {
            if c == caminho {
                return Ok(Some(e.clone()));
            }
        }
        let r = self.buscar_sem_cache(caminho)?;
        if let Some(e) = &r {
            self.busca = Some((String::from(caminho), e.clone()));
        }
        Ok(r)
    }

    fn buscar_sem_cache(&mut self, caminho: &str) -> Result<Option<Entrada>, Error> {
        let mut d = self.dir_raiz();
        let partes: Vec<&str> = caminho.split('/').filter(|p| !p.is_empty()).collect();
        let mut atual: Option<Entrada> = None;
        for (i, p) in partes.iter().enumerate() {
            if i > 0 && !atual.as_ref().map(|e| e.dir).unwrap_or(false) {
                return Ok(None);
            }
            match self.acha_em(&d, p)? {
                None => return Ok(None),
                Some(e) => {
                    d = e.como_dir();
                    atual = Some(e);
                }
            }
        }
        Ok(atual)
    }

    /// Lista um diretório pelo caminho (vazio = raiz).
    pub fn listar(&mut self, caminho: &str) -> Result<Vec<Entrada>, Error> {
        let d = if caminho.split('/').all(|p| p.is_empty()) {
            self.dir_raiz()
        } else {
            match self.buscar(caminho)? {
                Some(e) if e.dir => e.como_dir(),
                _ => return Err(Error::Argumento),
            }
        };
        self.ler_dir(&d)
    }

    /// Lê o arquivo inteiro.
    pub fn ler_arquivo(&mut self, e: &Entrada) -> Result<Vec<u8>, Error> {
        if e.dir {
            return Err(Error::Argumento);
        }
        if e.tam == 0 {
            return Ok(Vec::new());
        }
        self.le_cadeia(e.primeiro, e.sem_fat, e.valido.min(e.tam))
    }

    /// Lê até `buf.len()` bytes a partir de `desloc`; devolve quantos leu.
    pub fn ler_em(&mut self, e: &Entrada, desloc: u64, buf: &mut [u8]) -> Result<usize, Error> {
        let fim = e.valido.min(e.tam);
        if desloc >= fim {
            return Ok(0);
        }
        let n = (buf.len() as u64).min(fim - desloc) as usize;
        let cb = self.bytes_por_cluster();
        let mut c = self.cluster_do_byte(e.primeiro, e.sem_fat, desloc)?;
        let mut pos = 0usize;
        let mut off = desloc;
        while pos < n {
            let dentro = off % cb;
            let aqui = ((cb - dentro) as usize).min(n - pos);
            let primeiro_setor = dentro / SETOR as u64;
            let ultimo = (dentro + aqui as u64 - 1) / SETOR as u64;
            let mut tmp = alloc::vec![0u8; ((ultimo - primeiro_setor + 1) as usize) * SETOR];
            self.dev.read_many(self.lba_cluster(c) + primeiro_setor, &mut tmp)?;
            let ini = (dentro % SETOR as u64) as usize;
            buf[pos..pos + aqui].copy_from_slice(&tmp[ini..ini + aqui]);
            pos += aqui;
            off += aqui as u64;
            if pos < n {
                c = self.proximo(c, e.sem_fat)?.ok_or(Error::Formato)?;
            }
        }
        Ok(n)
    }

    // ------------------------------------------------------------------ escrita

    /// Aloca `n` clusters: contíguos se houver; senão fragmentados (cadeia na FAT).
    /// Devolve (primeiro, sem_fat).
    fn aloca(&mut self, n: u32) -> Result<(u32, bool), Error> {
        if n == 0 {
            return Ok((0, true));
        }
        if let Some(p) = self.acha_corrida(n)? {
            self.bitmap_marca(p, n, true)?;
            self.dica = p + n;
            return Ok((p, true));
        }
        // Fragmentado: um por um.
        let (livres, _) = self.uso()?;
        if (livres as u32) < n {
            return Err(Error::Cheio);
        }
        let mut lista: Vec<u32> = Vec::new();
        let mut c = 2u32;
        while (lista.len() as u32) < n && c < self.clusters + 2 {
            if self.bitmap_livre(c)? {
                lista.push(c);
            }
            c += 1;
        }
        for &c in &lista {
            self.bitmap_marca(c, 1, true)?;
        }
        for (i, &c) in lista.iter().enumerate() {
            let prox = if i + 1 < lista.len() { lista[i + 1] } else { 0xFFFF_FFFF };
            self.fat_set(c, prox)?;
        }
        Ok((lista[0], false))
    }

    /// Libera os clusters de um arquivo/pasta de `tam` bytes.
    fn libera(&mut self, primeiro: u32, sem_fat: bool, tam: u64) -> Result<(), Error> {
        if primeiro < 2 {
            return Ok(());
        }
        if sem_fat {
            let n = tam.div_ceil(self.bytes_por_cluster()).max(1) as u32;
            return self.bitmap_marca(primeiro, n, false);
        }
        let mut c = primeiro;
        loop {
            let prox = self.proximo(c, false)?;
            self.bitmap_marca(c, 1, false)?;
            self.fat_set(c, 0)?;
            match prox {
                Some(p) => c = p,
                None => break,
            }
        }
        Ok(())
    }

    /// Grava `dados` num cluster-heap já alocado (cadeia ou contíguo).
    fn escreve_dados(&mut self, primeiro: u32, sem_fat: bool, dados: &[u8]) -> Result<(), Error> {
        let cb = self.bytes_por_cluster() as usize;
        let mut c = primeiro;
        for (i, parte) in dados.chunks(cb).enumerate() {
            let mut v = parte.to_vec();
            v.resize(parte.len().div_ceil(SETOR) * SETOR, 0);
            self.dev.write(self.lba_cluster(c), &v)?;
            if (i + 1) * cb < dados.len() {
                c = self.proximo(c, sem_fat)?.ok_or(Error::Formato)?;
            }
        }
        Ok(())
    }

    fn monta_conjunto(&self, nome: &str, attr: u16, primeiro: u32, sem_fat: bool, tam: u64) -> Result<Vec<u8>, Error> {
        let n16: Vec<u16> = nome.encode_utf16().collect();
        if n16.is_empty() || n16.len() > 255 || nome.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Err(Error::Argumento);
        }
        let nf = n16.len().div_ceil(15);
        let mut c = alloc::vec![0u8; 32 * (2 + nf)];
        c[0] = 0x85;
        c[1] = (1 + nf) as u8;
        c[4..6].copy_from_slice(&attr.to_le_bytes());
        for o in [8, 12, 16] {
            c[o..o + 4].copy_from_slice(&DATA_FIXA.to_le_bytes());
        }
        let st = &mut c[32..64];
        st[0] = 0xC0;
        st[1] = 0x01 | if sem_fat { 0x02 } else { 0 };
        st[3] = n16.len() as u8;
        let h = tem_nome_hash(&self.up_str(nome));
        st[4..6].copy_from_slice(&h.to_le_bytes());
        st[8..16].copy_from_slice(&tam.to_le_bytes());
        st[20..24].copy_from_slice(&primeiro.to_le_bytes());
        st[24..32].copy_from_slice(&tam.to_le_bytes());
        for (k, trecho) in n16.chunks(15).enumerate() {
            let f = &mut c[64 + k * 32..96 + k * 32];
            f[0] = 0xC1;
            for (j, ch) in trecho.iter().enumerate() {
                f[2 + j * 2..4 + j * 2].copy_from_slice(&ch.to_le_bytes());
            }
        }
        let ck = checksum_conjunto(&c);
        c[2..4].copy_from_slice(&ck.to_le_bytes());
        Ok(c)
    }

    /// Cresce um diretório em um cluster. Devolve o `Dir` atualizado.
    fn cresce_dir(&mut self, d: &Dir, dono: Option<&Entrada>) -> Result<Dir, Error> {
        let cb = self.bytes_por_cluster();
        let mut novo = *d;
        // Tamanho atual em clusters.
        let n_atual = if d.sem_fat { d.tam / cb } else { self.dir_bytes(d)?.len() as u64 / cb } as u32;
        let ultimo = d.primeiro + n_atual - 1;
        let proximo_livre = if d.sem_fat && ultimo + 1 < self.clusters + 2 { self.bitmap_livre(ultimo + 1)? } else { false };
        let c_novo;
        let contiguo = d.sem_fat && proximo_livre;
        if contiguo {
            c_novo = ultimo + 1;
            self.bitmap_marca(c_novo, 1, true)?;
            novo.tam = d.tam + cb;
        } else {
            c_novo = self.aloca(1)?.0;
        }
        // Ordem segura: cluster zerado e fim de cadeia ANTES de ligá-lo ao diretório; assim, uma
        // queda no meio nunca deixa a cadeia apontando para um cluster sem marca de fim.
        let zero = alloc::vec![0u8; cb as usize];
        self.dev.write(self.lba_cluster(c_novo), &zero)?;
        if !contiguo {
            self.fat_set(c_novo, 0xFFFF_FFFF)?;
            if d.sem_fat {
                // Passa a usar a FAT: escreve a cadeia já existente (a entrada do diretório
                // ainda diz "sem FAT", então até aqui nada muda para quem lê).
                for k in 0..n_atual {
                    let atual = d.primeiro + k;
                    let prox = if k + 1 < n_atual { atual + 1 } else { c_novo };
                    self.fat_set(atual, prox)?;
                }
                novo.sem_fat = false;
            } else {
                let ult = ultimo_da_cadeia(self, d.primeiro)?;
                self.fat_set(ult, c_novo)?; // o "commit"
            }
        }
        // Atualiza a entrada do próprio diretório (tamanho / flag), se não for a raiz.
        if let Some(e) = dono {
            let novo_tam = if novo.sem_fat { novo.tam } else { (n_atual as u64 + 1) * cb };
            novo.tam = novo_tam;
            self.atualiza_stream(e, novo_tam, novo.sem_fat)?;
        }
        Ok(novo)
    }

    /// Reescreve o `Stream Extension` (tamanho/flag) de uma entrada e o checksum do conjunto.
    fn atualiza_stream(&mut self, e: &Entrada, tam: u64, sem_fat: bool) -> Result<(), Error> {
        let bytes = self.dir_bytes(&e.pai)?;
        let ini = e.idx * 32;
        let n = (e.nsec as usize + 1) * 32;
        let mut c = bytes[ini..ini + n].to_vec();
        c[32 + 1] = 0x01 | if sem_fat { 0x02 } else { 0 };
        c[32 + 8..32 + 16].copy_from_slice(&tam.to_le_bytes());
        c[32 + 24..32 + 32].copy_from_slice(&tam.to_le_bytes());
        let ck = checksum_conjunto(&c);
        c[2..4].copy_from_slice(&ck.to_le_bytes());
        self.escreve_em_dir(&e.pai, ini as u64, &c)
    }

    /// Acrescenta um conjunto de entradas ao diretório `d` (cujo dono é `dono`, `None` na raiz).
    fn insere_conjunto(&mut self, d: &Dir, dono: Option<&Entrada>, conjunto: &[u8]) -> Result<(), Error> {
        let n = conjunto.len() / 32;
        let mut d = *d;
        loop {
            let bytes = self.dir_bytes(&d)?;
            let total = bytes.len() / 32;
            // Primeira corrida de `n` entradas livres (não em uso) ou o fim do diretório.
            // Entradas em uso são puladas POR CONJUNTO (0x85 + secundárias), mesmo rasgado: as
            // entradas zeradas dentro de um conjunto rasgado não são espaço livre.
            let (mut ini, mut corrida) = (0usize, 0usize);
            let mut achou = None;
            let mut i = 0usize;
            while i < total {
                let t = bytes[i * 32];
                if t & 0x80 != 0 {
                    corrida = 0;
                    i += if t == 0x85 { 1 + bytes[i * 32 + 1] as usize } else { 1 };
                    continue;
                }
                if corrida == 0 {
                    ini = i;
                }
                corrida += 1;
                if corrida == n {
                    achou = Some(ini);
                    break;
                }
                i += 1;
            }
            if let Some(i) = achou {
                return self.escreve_em_dir(&d, (i * 32) as u64, conjunto);
            }
            d = self.cresce_dir(&d, dono)?;
        }
    }

    /// Resolve o diretório pai de um caminho e devolve (dir, dono do dir, nome final).
    fn pai_e_nome<'a>(&mut self, caminho: &'a str) -> Result<(Dir, Option<Entrada>, &'a str), Error> {
        let c = caminho.trim_matches('/');
        let (pai, nome) = c.rsplit_once('/').unwrap_or(("", c));
        if nome.is_empty() {
            return Err(Error::Argumento);
        }
        if pai.is_empty() {
            return Ok((self.dir_raiz(), None, nome));
        }
        match self.buscar(pai)? {
            Some(e) if e.dir => Ok((e.como_dir(), Some(e), nome)),
            _ => Err(Error::Argumento),
        }
    }

    /// Cria (ou substitui) um arquivo com `dados`.
    pub fn criar_arquivo(&mut self, caminho: &str, dados: &[u8]) -> Result<(), Error> {
        self.invalida();
        let r = self.criar_arquivo_i(caminho, dados);
        self.invalida(); // de novo: as buscas feitas POR DENTRO da operação guardaram o estado antigo
        r
    }

    fn criar_arquivo_i(&mut self, caminho: &str, dados: &[u8]) -> Result<(), Error> {
        let (pai, dono, nome) = self.pai_e_nome(caminho)?;
        let antigo = self.acha_em(&pai, nome)?;
        if let Some(a) = &antigo {
            if a.dir {
                return Err(Error::Argumento);
            }
        }
        let n = (dados.len() as u64).div_ceil(self.bytes_por_cluster()) as u32;
        let (primeiro, sem_fat) = self.aloca(n)?;
        let r = (|| {
            if n > 0 {
                self.escreve_dados(primeiro, sem_fat, dados)?;
            }
            // O conjunto novo entra antes de o antigo sair: queda no meio deixa um dos dois.
            let conj = self.monta_conjunto(nome, 0, primeiro, sem_fat, dados.len() as u64)?;
            self.insere_conjunto(&pai, dono.as_ref(), &conj)
        })();
        if let Err(e) = r {
            let _ = self.libera(primeiro, sem_fat, dados.len() as u64);
            return Err(e);
        }
        if let Some(a) = antigo {
            // O antigo agora está num diretório possivelmente maior; relê.
            if let Some(a2) = self.acha_antigo(&pai, nome, primeiro)? {
                self.remove_entrada(&a2)?;
            } else {
                let _ = a;
            }
        }
        Ok(())
    }

    /// Acha a entrada de `nome` que NÃO é a recém-criada (a de `primeiro` diferente).
    fn acha_antigo(&mut self, d: &Dir, nome: &str, novo_primeiro: u32) -> Result<Option<Entrada>, Error> {
        for e in self.ler_dir(d)? {
            if e.nome == nome && e.primeiro != novo_primeiro {
                return Ok(Some(e));
            }
        }
        Ok(None)
    }

    pub fn criar_pasta(&mut self, caminho: &str) -> Result<(), Error> {
        self.invalida();
        let r = self.criar_pasta_i(caminho);
        self.invalida(); // de novo: as buscas feitas POR DENTRO da operação guardaram o estado antigo
        r
    }

    fn criar_pasta_i(&mut self, caminho: &str) -> Result<(), Error> {
        let (pai, dono, nome) = self.pai_e_nome(caminho)?;
        if self.acha_em(&pai, nome)?.is_some() {
            return Err(Error::Argumento);
        }
        let (c, sem_fat) = self.aloca(1)?;
        let zero = alloc::vec![0u8; self.bytes_por_cluster() as usize];
        self.dev.write(self.lba_cluster(c), &zero)?;
        let conj = self.monta_conjunto(nome, ATTR_DIR, c, sem_fat, self.bytes_por_cluster())?;
        if let Err(e) = self.insere_conjunto(&pai, dono.as_ref(), &conj) {
            let _ = self.libera(c, sem_fat, self.bytes_por_cluster());
            return Err(e);
        }
        Ok(())
    }

    // ------------------------------------------------------------------ medida de gravação (benchmark)

    /// Mede, com o relógio `agora` (em us), gravações pequenas num pedaço do volume que reserva só para isto e
    /// libera no fim (nenhum arquivo é tocado): devolve (tempos de `n` gravações de UM setor = CMD24, tempos de `n`
    /// gravações de 4 KiB em posições pseudo-aleatórias alinhadas a 4 KiB = CMD25 de 8 setores). A área de 2 MiB
    /// fica com lixo (era espaço livre). Erro `Cheio` se não houver 2 MiB livres e contíguos.
    pub fn medir_escrita(&mut self, n: usize, agora: &mut dyn FnMut() -> u64) -> Result<(Vec<u64>, Vec<u64>), Error> {
        self.invalida();
        let cb = self.bytes_por_cluster();
        let total = (2u64 << 20).max(cb);
        let nclusters = total.div_ceil(cb) as u32;
        let (primeiro, sem_fat) = self.aloca(nclusters)?;
        if !sem_fat {
            let _ = self.libera(primeiro, false, total);
            return Err(Error::Cheio);
        }
        let base = self.lba_cluster(primeiro);
        let setores = nclusters as u64 * (cb / SETOR as u64);
        let buf = [0xA5u8; 4096];
        let r = (|| -> Result<(Vec<u64>, Vec<u64>), Error> {
            let mut unitaria = Vec::with_capacity(n);
            for i in 0..n as u64 {
                let lba = base + (i * 37 + 11) % setores; // espalhado pela área, sem repetir os primeiros `n`
                let t0 = agora();
                self.dev.write(lba, &buf[..SETOR])?;
                unitaria.push(agora().saturating_sub(t0));
            }
            let mut aleatoria = Vec::with_capacity(n);
            let mut x = 0x2545_F491_4F6C_DD1Du64;
            for _ in 0..n {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let lba = base + (x % (setores / 8)) * 8;
                let t0 = agora();
                self.dev.write(lba, &buf)?;
                aleatoria.push(agora().saturating_sub(t0));
            }
            Ok((unitaria, aleatoria))
        })();
        let _ = self.libera(primeiro, true, total);
        r
    }

    // ------------------------------------------------------------------ escrita em etapas

    /// Começa um arquivo `<prefixo>NNNNN.<ext>` (NNNNN = o maior número já usado na pasta + 1) com `tam` bytes
    /// conhecidos de antemão, SEM guardar o arquivo na RAM: reserva os clusters (bitmap) e devolve o estado.
    /// A pasta (um nível, ex. "capturas") é criada se faltar. O arquivo só aparece no diretório em `concluir`.
    pub fn comecar_numerado(&mut self, pasta: &str, prefixo: &str, ext: &str, tam: u64) -> Result<NovoArquivo, Error> {
        self.invalida();
        let pasta = pasta.trim_matches('/');
        if !pasta.is_empty() && self.buscar_sem_cache(pasta)?.is_none() {
            self.criar_pasta(pasta)?;
        }
        let dir = if pasta.is_empty() {
            self.dir_raiz()
        } else {
            match self.buscar_sem_cache(pasta)? {
                Some(e) if e.dir => e.como_dir(),
                _ => return Err(Error::Argumento),
            }
        };
        let mut maior = 0u32;
        for e in self.ler_dir(&dir)? {
            if let Some(resto) = e.nome.strip_prefix(prefixo) {
                if let Some(num) = resto.strip_suffix(&alloc::format!(".{ext}")) {
                    if num.len() == 5 && num.bytes().all(|b| b.is_ascii_digit()) {
                        maior = maior.max(num.parse().unwrap_or(0));
                    }
                }
            }
        }
        let numero = maior + 1;
        let nome = alloc::format!("{prefixo}{numero:05}.{ext}");
        let caminho = if pasta.is_empty() { nome.clone() } else { alloc::format!("{pasta}/{nome}") };
        let mut f = self.comecar(&caminho, tam)?;
        f.numero = numero;
        Ok(f)
    }

    /// Começa o arquivo `caminho` (que NÃO pode existir) com `tam` bytes: reserva os clusters.
    pub fn comecar(&mut self, caminho: &str, tam: u64) -> Result<NovoArquivo, Error> {
        self.invalida();
        let (pai, _dono, nome) = self.pai_e_nome(caminho)?;
        if self.acha_em(&pai, nome)?.is_some() {
            return Err(Error::Argumento);
        }
        // O nome tem de ser válido ANTES de reservar espaço (monta_conjunto confere).
        self.monta_conjunto(nome, 0, 0, true, 0)?;
        let n = tam.div_ceil(self.bytes_por_cluster()) as u32;
        let (primeiro, sem_fat) = self.aloca(n)?;
        let mut clusters = Vec::with_capacity(n as usize);
        if n > 0 {
            if sem_fat {
                clusters.extend((0..n).map(|k| primeiro + k));
            } else {
                let mut c = primeiro;
                for k in 0..n {
                    clusters.push(c);
                    if k + 1 < n {
                        c = self.proximo(c, false)?.ok_or(Error::Formato)?;
                    }
                }
            }
        }
        Ok(NovoArquivo { caminho: String::from(caminho.trim_matches('/')), numero: 0, tam, escrito: 0, clusters, sem_fat })
    }

    /// Quantos bytes o próximo `escrever_pedaco` vai pedir (0 = o arquivo já está completo). Serve a quem recebe
    /// os dados aos poucos (o app escreve em blocos de qualquer tamanho): junta até este tanto e só então grava.
    pub fn proximo_pedaco(&self, f: &NovoArquivo) -> usize {
        if f.escrito >= f.tam {
            return 0;
        }
        let cb = self.bytes_por_cluster();
        let primeiro = (f.escrito / cb) as usize;
        let max_clusters = ((64 * 1024) / cb).max(1) as usize;
        let mut run = 1usize;
        while run < max_clusters && primeiro + run < f.clusters.len() && f.clusters[primeiro + run] == f.clusters[primeiro + run - 1] + 1 {
            run += 1;
        }
        (run as u64 * cb).min(f.tam - f.escrito) as usize
    }

    /// Grava o próximo pedaço (até 64 KiB, em clusters seguidos) chamando `fill(deslocamento, buffer)`
    /// para obter os bytes. Devolve `true` quando o arquivo todo já foi gravado.
    pub fn escrever_pedaco(&mut self, f: &mut NovoArquivo, fill: &mut dyn FnMut(usize, &mut [u8])) -> Result<bool, Error> {
        if f.escrito >= f.tam {
            return Ok(true);
        }
        let cb = self.bytes_por_cluster();
        let primeiro = (f.escrito / cb) as usize;
        let bytes = self.proximo_pedaco(f);
        let mut buf = alloc::vec![0u8; bytes.div_ceil(SETOR) * SETOR];
        fill(f.escrito as usize, &mut buf[..bytes]);
        self.dev.write(self.lba_cluster(f.clusters[primeiro]), &buf)?;
        f.escrito += bytes as u64;
        Ok(f.escrito >= f.tam)
    }

    /// Publica o arquivo no diretório (só se todos os bytes foram gravados). Um corte antes disto deixa
    /// apenas clusters marcados sem dono (o arquivo não existe).
    pub fn concluir(&mut self, f: &NovoArquivo) -> Result<(), Error> {
        if f.escrito < f.tam {
            return Err(Error::Argumento);
        }
        self.invalida();
        let (pai, dono, nome) = self.pai_e_nome(&f.caminho)?;
        let primeiro = f.clusters.first().copied().unwrap_or(0);
        let conj = self.monta_conjunto(nome, 0, primeiro, f.sem_fat, f.tam)?;
        let r = self.insere_conjunto(&pai, dono.as_ref(), &conj);
        self.invalida();
        r
    }

    /// Desiste: libera os clusters reservados (nada foi publicado).
    pub fn abortar(&mut self, f: NovoArquivo) -> Result<(), Error> {
        self.invalida();
        self.libera(f.clusters.first().copied().unwrap_or(0), f.sem_fat, f.tam)
    }

    /// Marca o conjunto de entradas como não usado (bit 7 limpo).
    fn marca_apagada(&mut self, e: &Entrada) -> Result<(), Error> {
        let bytes = self.dir_bytes(&e.pai)?;
        let ini = e.idx * 32;
        for k in 0..=e.nsec as usize {
            let off = ini + k * 32;
            self.escreve_em_dir(&e.pai, off as u64, &[bytes[off] & 0x7F])?;
        }
        Ok(())
    }

    fn remove_entrada(&mut self, e: &Entrada) -> Result<(), Error> {
        self.marca_apagada(e)?;
        self.libera(e.primeiro, e.sem_fat, e.tam)
    }

    /// Apaga um arquivo ou uma pasta vazia.
    pub fn apagar(&mut self, caminho: &str) -> Result<(), Error> {
        self.invalida();
        let r = self.apagar_i(caminho);
        self.invalida(); // de novo: as buscas feitas POR DENTRO da operação guardaram o estado antigo
        r
    }

    fn apagar_i(&mut self, caminho: &str) -> Result<(), Error> {
        let Some(e) = self.buscar(caminho)? else { return Err(Error::Argumento) };
        if e.dir && !self.ler_dir(&e.como_dir())?.is_empty() {
            return Err(Error::Argumento);
        }
        self.remove_entrada(&e)
    }

    /// Move/renomeia sem copiar dados (o destino não pode existir).
    pub fn renomear(&mut self, origem: &str, destino: &str) -> Result<(), Error> {
        self.invalida();
        let r = self.renomear_i(origem, destino);
        self.invalida(); // de novo: as buscas feitas POR DENTRO da operação guardaram o estado antigo
        r
    }

    fn renomear_i(&mut self, origem: &str, destino: &str) -> Result<(), Error> {
        let Some(e) = self.buscar(origem)? else { return Err(Error::Argumento) };
        let (pai, dono, nome) = self.pai_e_nome(destino)?;
        // Não dá para mover uma pasta para dentro dela mesma.
        let o = origem.trim_matches('/');
        let d = destino.trim_matches('/');
        if e.dir && d.starts_with(&alloc::format!("{o}/")) {
            return Err(Error::Argumento);
        }
        // Destino que já existe (como o `mv` do Unix): um ARQUIVO sobre outro arquivo substitui o destino; pasta em
        // qualquer dos lados é erro. O mesmo nome (origem == destino) não faz nada.
        if let Some(dest) = self.acha_em(&pai, nome)? {
            if dest.pai == e.pai && dest.idx == e.idx {
                return Ok(());
            }
            if dest.dir || e.dir {
                return Err(Error::Argumento);
            }
            self.remove_entrada(&dest)?;
        }
        let conj = self.monta_conjunto(nome, e.attr, e.primeiro, e.sem_fat, e.tam)?;
        self.insere_conjunto(&pai, dono.as_ref(), &conj)?;
        // Relê (a origem pode ter mudado de lugar se o diretório cresceu) e apaga só o conjunto velho.
        let velha = {
            let mut achada = None;
            for x in self.ler_dir(&e.pai)? {
                if x.primeiro == e.primeiro && x.idx == e.idx {
                    achada = Some(x);
                }
            }
            achada
        };
        if let Some(v) = velha {
            self.marca_apagada(&v)?;
        }
        Ok(())
    }
}

fn ultimo_da_cadeia<D: BlockDev>(v: &mut ExFat<D>, primeiro: u32) -> Result<u32, Error> {
    let mut c = primeiro;
    while let Some(p) = v.proximo(c, false)? {
        c = p;
    }
    Ok(c)
}

fn alinha(v: u64, a: u64) -> u64 {
    v.div_ceil(a) * a
}

/// Formata `total` setores a partir de `base` como exFAT MÍNIMO (512 B/setor, 1 FAT, tabela up-case só ASCII,
/// sem checksum da região de boot nem cópia de reserva). Serve para testes e para imagens de QEMU; o Windows
/// não reconhece como volume de produção: no cartão real é o Windows que formata.
pub fn formatar<D: BlockDev>(dev: &mut D, base: u64, total: u64, spc_shift: u32, rotulo: &str) -> Result<(), Error> {
    let spc = 1u64 << spc_shift;
    let fat_off = 24u64;
    if total < fat_off + 8 * spc || spc_shift > 25 {
        return Err(Error::Argumento);
    }
    let mut heap_off = alinha(fat_off + 8, spc);
    let mut count = 0u64;
    for _ in 0..4 {
        count = total.saturating_sub(heap_off) >> spc_shift;
        let fat_len = ((count + 2) * 4).div_ceil(512);
        heap_off = alinha(fat_off + fat_len, spc);
    }
    let fat_len = ((count + 2) * 4).div_ceil(512);
    let cb = spc * 512;
    let bm_bytes = count.div_ceil(8);
    let nb = bm_bytes.div_ceil(cb);
    let (c_bm, c_up, c_root) = (2u64, 2 + nb, 3 + nb);
    if count < c_root + 2 {
        return Err(Error::Argumento);
    }
    let mut v = [0u8; 512];
    v[0..3].copy_from_slice(&[0xEB, 0x76, 0x90]);
    v[3..11].copy_from_slice(b"EXFAT   ");
    v[64..72].copy_from_slice(&base.to_le_bytes());
    v[72..80].copy_from_slice(&total.to_le_bytes());
    v[80..84].copy_from_slice(&(fat_off as u32).to_le_bytes());
    v[84..88].copy_from_slice(&(fat_len as u32).to_le_bytes());
    v[88..92].copy_from_slice(&(heap_off as u32).to_le_bytes());
    v[92..96].copy_from_slice(&(count as u32).to_le_bytes());
    v[96..100].copy_from_slice(&(c_root as u32).to_le_bytes());
    v[104..106].copy_from_slice(&0x0100u16.to_le_bytes());
    v[108] = 9;
    v[109] = spc_shift as u8;
    v[110] = 1;
    v[510] = 0x55;
    v[511] = 0xAA;
    dev.write(base, &v)?;
    // FAT: 0 e 1 reservados; bitmap em cadeia; up-case e raiz de um cluster.
    let mut fat = alloc::vec![0u8; (fat_len * 512) as usize];
    let mut set = |c: u64, val: u32| fat[(c * 4) as usize..(c * 4) as usize + 4].copy_from_slice(&val.to_le_bytes());
    set(0, 0xFFFF_FFF8);
    set(1, 0xFFFF_FFFF);
    for i in 0..nb {
        set(c_bm + i, if i + 1 < nb { (c_bm + i + 1) as u32 } else { 0xFFFF_FFFF });
    }
    set(c_up, 0xFFFF_FFFF);
    set(c_root, 0xFFFF_FFFF);
    dev.write(base + fat_off, &fat)?;
    let lba = |c: u64| base + heap_off + (c - 2) * spc;
    // Bitmap: clusters 2..=c_root usados.
    let mut bm = alloc::vec![0u8; (nb * cb) as usize];
    for c in 2..=c_root {
        let b = c - 2;
        bm[(b / 8) as usize] |= 1 << (b % 8);
    }
    dev.write(lba(c_bm), &bm)?;
    // Up-case: a-z -> A-Z (só ASCII; o resto é identidade).
    let mut up = alloc::vec![0u8; cb as usize];
    for i in 0..128u16 {
        let u = if (b'a' as u16..=b'z' as u16).contains(&i) { i - 32 } else { i };
        up[i as usize * 2..i as usize * 2 + 2].copy_from_slice(&u.to_le_bytes());
    }
    dev.write(lba(c_up), &up)?;
    // Raiz: rótulo (até 11 caracteres), bitmap, up-case.
    let mut root = alloc::vec![0u8; cb as usize];
    root[0] = 0x83;
    let lab: Vec<u16> = rotulo.encode_utf16().take(11).collect();
    root[1] = lab.len() as u8;
    for (i, ch) in lab.iter().enumerate() {
        root[2 + i * 2..4 + i * 2].copy_from_slice(&ch.to_le_bytes());
    }
    root[32] = 0x81;
    root[32 + 20..32 + 24].copy_from_slice(&(c_bm as u32).to_le_bytes());
    root[32 + 24..32 + 32].copy_from_slice(&bm_bytes.to_le_bytes());
    root[64] = 0x82;
    root[64 + 20..64 + 24].copy_from_slice(&(c_up as u32).to_le_bytes());
    root[64 + 24..64 + 32].copy_from_slice(&256u64.to_le_bytes());
    dev.write(lba(c_root), &root)?;
    dev.flush()
}
