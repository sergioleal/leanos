//! FAT32 com nomes longos (VFAT) e nomes SENSÍVEIS À CAIXA, como no Unix: "Leia.txt" e "leia.txt"
//! são arquivos diferentes e a busca compara os nomes iguais. O nome de um arquivo é o nome longo
//! (se tiver) ou o nome curto 8.3 com a caixa dos flags NT (o jeito do Windows/Linux gravar "calc"
//! em minúsculas sem nome longo). Escrevemos assim: nomes que cabem em 8.3 numa caixa só ficam
//! como entrada curta + flags NT; os outros ganham entradas VFAT e um apelido "BASE~1.EXT" único.
//!
//! Estrutura de um volume FAT32:
//!   [setor de boot/BPB][setores reservados][FAT 1][FAT 2][área de dados...]
//! A área de dados é dividida em "clusters". Arquivos e diretórios são
//! correntes de clusters; a FAT é uma tabela onde FAT[n] = próximo cluster
//! depois de n (ou >= 0x0FFFFFF8 = fim da corrente).
//!
//! Criar um arquivo novo, na ordem que protege o volume de um corte de energia:
//!   1. achar clusters livres (FAT[n] == 0);
//!   2. gravar os DADOS neles (ainda ninguém aponta para lá);
//!   3. gravar a corrente na FAT (nas duas cópias);
//!   4. por último, a ENTRADA no diretório, que é o que faz o arquivo "existir";
//!   5. atualizar o FSInfo (contagem de clusters livres e dica do próximo livre).
//! Se algo falhar antes do passo 3, os clusters continuam livres e nada se perde.

use super::BlockDevice;
use alloc::string::String;
use alloc::vec::Vec;

const SECTOR: usize = 512;
const ATTR_DIR: u8 = 0x10;
const ATTR_VOLUME: u8 = 0x08;
const ATTR_LFN: u8 = 0x0F;

#[derive(Clone, Debug)]
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
    pub cluster: u32,
    pub size: u32,
}

pub struct Fat32<D: BlockDevice> {
    dev: D,
    sectors_per_cluster: u32,
    fat_lba: u64,
    data_lba: u64,
    root_cluster: u32,
    pub label: String,
    /// Cache de um setor da FAT (leituras seguidas da corrente caem no mesmo setor).
    fat_cache: Option<(u64, [u8; SECTOR])>,
    nfats: u64,
    /// Setores por cópia da FAT.
    fat_size: u64,
    /// Setor do FSInfo (contagem de clusters livres), se o volume tiver.
    fsinfo_lba: Option<u64>,
    /// Quantos clusters de dados o volume tem (os números válidos vão de 2 a total+1).
    total_clusters: u32,
}

/// Um arquivo novo em construção (veja o comentário do módulo).
pub struct NewFile {
    chain: Vec<u32>,
    name: String,
    /// Tamanho do arquivo em bytes.
    pub size: usize,
    /// Quantos bytes já foram gravados nos clusters.
    pub written: usize,
    /// Número usado no nome (SCR00007.BMP -> 7).
    pub number: u32,
}

const EOC: u32 = 0x0FFF_FFFF;

/// Quem diz a data/hora (formato FAT) das entradas novas. Sem relógio (testes de host) vale uma
/// data fixa. O kernel registra `clock::fat_now` com `set_time_source`.
static TIME_SOURCE: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

pub fn set_time_source(f: fn() -> (u16, u16)) {
    TIME_SOURCE.store(f as usize, core::sync::atomic::Ordering::Relaxed);
}

fn fat_time() -> (u16, u16) {
    match TIME_SOURCE.load(core::sync::atomic::Ordering::Relaxed) {
        0 => (((2026 - 1980) << 9) | (11 << 5) | 28, 12 << 11), // 2026-11-28 12:00
        f => (unsafe { core::mem::transmute::<usize, fn() -> (u16, u16)>(f) })(),
    }
}
/// Quantos setores gravar por comando ao cartão (64 KiB).
const CHUNK_SECTORS: u64 = 128;

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl<D: BlockDevice> Fat32<D> {
    /// Procura a primeira partição FAT32 na tabela MBR (ou um volume sem MBR).
    pub fn mount(dev: D) -> Result<Self, &'static str> {
        let mut s = [0u8; SECTOR];
        dev.read(0, &mut s).map_err(|_| "erro lendo o setor 0")?;
        if s[510] != 0x55 || s[511] != 0xAA {
            return Err("setor 0 sem assinatura 55AA");
        }
        // Setor 0 já é um BPB FAT32? (cartão formatado sem tabela de partições)
        let mut part_lba = 0u64;
        if &s[82..87] != b"FAT32" {
            let found = (0..4).map(|i| 446 + i * 16).find(|&e| matches!(s[e + 4], 0x0B | 0x0C));
            let e = found.ok_or("nenhuma particao FAT32 no MBR")?;
            part_lba = u32_at(&s, e + 8) as u64;
            dev.read(part_lba, &mut s).map_err(|_| "erro lendo o BPB")?;
        }
        if u16_at(&s, 11) as usize != SECTOR {
            return Err("so setores de 512 bytes sao suportados");
        }
        let spc = s[13] as u32;
        let reserved = u16_at(&s, 14) as u64;
        let nfats = s[16] as u64;
        let fat_size = u32_at(&s, 36) as u64;
        let root_cluster = u32_at(&s, 44);
        if spc == 0 || !spc.is_power_of_two() || spc > 128 || fat_size == 0 || nfats == 0 || nfats > 2 || reserved == 0 {
            return Err("BPB invalido (nao e FAT32?)");
        }
        let label = String::from_utf8_lossy(&s[71..82]).trim_end().into();
        let total_sectors = match u32_at(&s, 32) {
            0 => u16_at(&s, 19) as u64,
            n => n as u64,
        };
        let meta = reserved + nfats * fat_size;
        if total_sectors <= meta {
            return Err("BPB invalido (total de setores menor que as FATs)");
        }
        let data_sectors = total_sectors - meta;
        let n_clusters = data_sectors / spc as u64;
        // A FAT precisa ter uma entrada de 4 bytes para cada cluster (+2 reservadas).
        if n_clusters == 0 || (n_clusters + 2) * 4 > fat_size * SECTOR as u64 {
            return Err("BPB invalido (FAT menor que o numero de clusters)");
        }
        if root_cluster < 2 || root_cluster as u64 >= n_clusters + 2 {
            return Err("BPB invalido (cluster da raiz fora do volume)");
        }
        let fsinfo = u16_at(&s, 48) as u64;
        Ok(Self {
            dev,
            sectors_per_cluster: spc,
            fat_lba: part_lba + reserved,
            data_lba: part_lba + reserved + nfats * fat_size,
            root_cluster,
            label,
            fat_cache: None,
            nfats,
            fat_size,
            fsinfo_lba: (fsinfo != 0 && fsinfo != 0xFFFF).then_some(part_lba + fsinfo),
            total_clusters: (data_sectors / spc as u64) as u32,
        })
    }

    /// Confere que `cluster` existe no volume (0 e 1 são reservados).
    fn check_cluster(&self, cluster: u32) -> Result<(), &'static str> {
        if cluster < 2 || cluster as u64 >= self.total_clusters as u64 + 2 {
            return Err("cluster invalido (fora do volume)");
        }
        Ok(())
    }

    fn cluster_lba(&self, cluster: u32) -> u64 {
        self.data_lba + (cluster as u64 - 2) * self.sectors_per_cluster as u64
    }

    fn next_cluster(&mut self, cluster: u32) -> Result<Option<u32>, &'static str> {
        self.check_cluster(cluster)?;
        let offset = cluster as u64 * 4;
        let lba = self.fat_lba + offset / SECTOR as u64;
        if self.fat_cache.as_ref().is_none_or(|(l, _)| *l != lba) {
            let mut s = [0u8; SECTOR];
            self.dev.read(lba, &mut s).map_err(|_| "erro lendo a FAT")?;
            self.fat_cache = Some((lba, s));
        }
        let s = &self.fat_cache.as_ref().unwrap().1;
        let next = u32_at(s, (offset % SECTOR as u64) as usize) & 0x0FFF_FFFF;
        if next >= 0x0FFF_FFF8 {
            return Ok(None); // fim da corrente
        }
        // Livre (0), reservado (1), cluster defeituoso (0x0FFFFFF7) ou fora do volume no meio
        // de uma corrente: a FAT está corrompida.
        self.check_cluster(next).map_err(|_| "corrente da FAT invalida")?;
        Ok(Some(next))
    }

    /// Lê uma corrente de clusters inteira (até `limit` bytes).
    fn read_chain(&mut self, first: u32, limit: usize) -> Result<Vec<u8>, &'static str> {
        // Reserva o tamanho EXATO (em setores) de uma vez: com `Vec::new()` + extend a capacidade dobrava e um arquivo de
        // 9,1 MB pedia 16 MiB contiguos no heap de 32 MiB (panico "memory allocation of 16777216 bytes failed", #0306).
        // Diretorios (limit 1 MiB) reservam so 64 KiB; arquivos pequenos tambem; o resto cresce normalmente.
        let mut out = Vec::new();
        let reserva = if limit == usize::MAX { 0 } else { limit.div_ceil(SECTOR) * SECTOR };
        let reserva = if reserva > (1 << 20) { reserva } else { reserva.min(64 * 1024) };
        if out.try_reserve_exact(reserva).is_err() {
            return Err("memoria insuficiente para ler o arquivo");
        }
        let mut cluster = Some(first);
        let mut s = [0u8; SECTOR];
        let mut hops = 0u32;
        // Brent: detecta ciclo (cluster que aponta para um anterior) sem alocar memoria.
        let (mut tortoise, mut steps, mut power) = (0u32, 0u32, 1u32);
        while let Some(c) = cluster {
            self.check_cluster(c)?;
            hops += 1;
            if hops > self.total_clusters || c == tortoise {
                return Err("corrente da FAT circular");
            }
            steps += 1;
            if steps == power {
                tortoise = c;
                steps = 0;
                power = power.saturating_mul(2);
            }
            let lba = self.cluster_lba(c);
            for i in 0..self.sectors_per_cluster as u64 {
                if out.len() >= limit {
                    return Ok(out);
                }
                self.dev.read(lba + i, &mut s).map_err(|_| "erro lendo dados")?;
                if out.try_reserve(SECTOR).is_err() {
                    return Err("memoria insuficiente para ler o arquivo");
                }
                out.extend_from_slice(&s);
            }
            cluster = self.next_cluster(c)?;
        }
        Ok(out)
    }

    /// Entradas do diretório (sem "." e ".."), com o nome verdadeiro de cada uma.
    pub fn read_dir(&mut self, cluster: u32) -> Result<Vec<DirEntry>, &'static str> {
        Ok(self.scan(cluster)?.into_iter().map(|r| r.entry).collect())
    }

    /// Encontra um caminho como "/bin/hello". Os nomes são comparados IGUAIS: a caixa conta.
    pub fn lookup(&mut self, path: &str) -> Result<DirEntry, &'static str> {
        let mut cur = DirEntry { name: "/".into(), is_dir: true, cluster: self.root_cluster, size: 0 };
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if !cur.is_dir {
                return Err("nao e um diretorio");
            }
            let entries = self.read_dir(cur.cluster)?;
            cur = entries.into_iter().find(|e| e.name == part).ok_or("arquivo nao encontrado")?;
        }
        Ok(cur)
    }

    /// Lê o diretório inteiro: monta o nome longo de cada entrada (e confere o checksum), aplica os
    /// flags de caixa NT aos nomes curtos e guarda onde cada uma está (para apagar/renomear).
    fn scan(&mut self, dir: u32) -> Result<Vec<Raw>, &'static str> {
        let raw = self.read_chain(dir, 1 << 20)?;
        let mut out = Vec::new();
        let mut acc = LfnAcc::new();
        for (i, e) in raw.chunks_exact(32).enumerate() {
            match e[0] {
                0x00 => break, // fim do diretório
                0xE5 => {
                    acc = LfnAcc::new();
                    continue;
                }
                _ => {}
            }
            let attr = e[11];
            if attr & 0x3F == ATTR_LFN {
                acc.push(i, e);
                continue;
            }
            let lfn = core::mem::replace(&mut acc, LfnAcc::new());
            if attr & ATTR_VOLUME != 0 {
                continue; // rótulo do volume
            }
            let mut short = [0u8; 11];
            short.copy_from_slice(&e[..11]);
            let name = lfn.name_for(&short).unwrap_or_else(|| short_name(e));
            if name == "." || name == ".." {
                continue;
            }
            let mut r = [0u8; 32];
            r.copy_from_slice(e);
            out.push(Raw {
                entry: DirEntry {
                    name,
                    is_dir: attr & ATTR_DIR != 0,
                    cluster: ((u16_at(e, 20) as u32) << 16) | u16_at(e, 26) as u32,
                    size: u32_at(e, 28),
                },
                raw: r,
                short,
                first_idx: lfn.first.unwrap_or(i),
                idx: i,
            });
        }
        Ok(out)
    }

    pub fn read_file(&mut self, entry: &DirEntry) -> Result<Vec<u8>, &'static str> {
        self.read_file_upto(entry, usize::MAX)
    }

    /// Lê no máximo `max` bytes do começo do arquivo (sem carregar o resto no heap).
    pub fn read_file_upto(&mut self, entry: &DirEntry, max: usize) -> Result<Vec<u8>, &'static str> {
        if entry.is_dir {
            return Err("e um diretorio");
        }
        let want = (entry.size as usize).min(max);
        if want == 0 {
            return Ok(Vec::new());
        }
        let mut data = self.read_chain(entry.cluster, want)?;
        if data.len() < want {
            return Err("arquivo truncado (corrente menor que o tamanho)");
        }
        data.truncate(want);
        Ok(data)
    }

    pub fn root(&self) -> u32 {
        self.root_cluster
    }

    // ------------------------------------------------------------ escrita

    fn cluster_bytes(&self) -> usize {
        self.sectors_per_cluster as usize * SECTOR
    }

    fn write_sectors(&mut self, lba: u64, data: &[u8]) -> Result<(), &'static str> {
        self.fat_cache = None;
        self.dev.write(lba, data).map_err(|_| "erro ao gravar no cartao")
    }

    fn read_sector(&mut self, lba: u64, buf: &mut [u8; SECTOR]) -> Result<(), &'static str> {
        self.dev.read(lba, buf).map_err(|_| "erro ao ler o cartao")
    }

    /// Dica do próximo cluster livre, guardada no FSInfo.
    fn next_free_hint(&mut self) -> Option<u32> {
        let lba = self.fsinfo_lba?;
        let mut s = [0u8; SECTOR];
        self.read_sector(lba, &mut s).ok()?;
        let valid = u32_at(&s, 0) == 0x4161_5252 && u32_at(&s, 484) == 0x6141_7272;
        let hint = u32_at(&s, 492);
        (valid && hint != 0xFFFF_FFFF).then_some(hint)
    }

    /// Atualiza o FSInfo: `delta` clusters livres a mais (negativo = a menos) e a
    /// dica do próximo livre. Se o volume não tiver FSInfo válido, não faz nada.
    fn update_fsinfo(&mut self, delta: i64, next_hint: u32) -> Result<(), &'static str> {
        let Some(lba) = self.fsinfo_lba else { return Ok(()) };
        let mut s = [0u8; SECTOR];
        self.read_sector(lba, &mut s)?;
        if u32_at(&s, 0) != 0x4161_5252 || u32_at(&s, 484) != 0x6141_7272 {
            return Ok(());
        }
        let free = u32_at(&s, 488);
        if free != 0xFFFF_FFFF {
            let new = (free as i64 + delta).clamp(0, self.total_clusters as i64) as u32;
            s[488..492].copy_from_slice(&new.to_le_bytes());
        }
        s[492..496].copy_from_slice(&next_hint.to_le_bytes());
        self.write_sectors(lba, &s)
    }

    /// Acha `count` clusters livres (FAT[n] == 0), começando perto da dica do FSInfo.
    fn find_free(&mut self, count: usize) -> Result<Vec<u32>, &'static str> {
        let limit = self.total_clusters + 2; // números válidos: 2..limit
        let hint = self.next_free_hint().filter(|&h| (2..limit).contains(&h)).unwrap_or(2);
        let mut found = Vec::with_capacity(count);
        let mut buf = [0u8; SECTOR];
        let mut loaded = u64::MAX;
        let mut c = hint;
        for _ in 0..(limit - 2) {
            if found.len() == count {
                break;
            }
            let lba = self.fat_lba + (c as u64 * 4) / SECTOR as u64;
            if lba != loaded {
                self.read_sector(lba, &mut buf)?;
                loaded = lba;
            }
            if u32_at(&buf, ((c as u64 * 4) % SECTOR as u64) as usize) & 0x0FFF_FFFF == 0 {
                found.push(c);
            }
            c = if c + 1 >= limit { 2 } else { c + 1 };
        }
        if found.len() < count { Err("cartao cheio") } else { Ok(found) }
    }

    /// Grava entradas da FAT (cluster, valor) nas duas cópias, um setor por vez.
    fn write_fat_entries(&mut self, entries: &[(u32, u32)]) -> Result<(), &'static str> {
        let mut sorted: Vec<(u32, u32)> = entries.to_vec();
        sorted.sort_unstable();
        let mut cur: Option<(u64, [u8; SECTOR])> = None;
        for (cluster, value) in sorted {
            let off = cluster as u64 * 4;
            let rel = off / SECTOR as u64;
            if cur.as_ref().map(|c| c.0) != Some(rel) {
                if let Some((r, buf)) = cur.take() {
                    self.flush_fat_sector(r, &buf)?;
                }
                let mut buf = [0u8; SECTOR];
                self.read_sector(self.fat_lba + rel, &mut buf)?;
                cur = Some((rel, buf));
            }
            let buf = &mut cur.as_mut().unwrap().1;
            let o = (off % SECTOR as u64) as usize;
            // Os 4 bits altos da entrada são reservados: preserva.
            let new = (u32_at(buf, o) & 0xF000_0000) | (value & 0x0FFF_FFFF);
            buf[o..o + 4].copy_from_slice(&new.to_le_bytes());
        }
        if let Some((r, buf)) = cur.take() {
            self.flush_fat_sector(r, &buf)?;
        }
        self.fat_cache = None;
        Ok(())
    }

    fn flush_fat_sector(&mut self, rel: u64, buf: &[u8; SECTOR]) -> Result<(), &'static str> {
        for copy in 0..self.nfats {
            self.write_sectors(self.fat_lba + copy * self.fat_size + rel, buf)?;
        }
        Ok(())
    }

    /// Grava `entries` (um nome longo + a entrada curta) em posições seguidas do diretório `dir`:
    /// reaproveita entradas apagadas e, se não couber, acrescenta clusters ao diretório. As
    /// entradas VFAT vão primeiro e a curta por último: um corte de energia no meio deixa só
    /// entradas VFAT soltas, que são ignoradas.
    fn put_entries(&mut self, dir: u32, entries: &[[u8; 32]]) -> Result<(), &'static str> {
        let n = entries.len();
        let raw = self.read_chain(dir, 1 << 20)?;
        let slots = raw.len() / 32;
        // Primeira sequência de `n` posições livres (apagadas, ou depois do fim do diretório).
        let (mut run_start, mut run) = (0usize, 0usize);
        let mut start = None;
        let mut tail = slots; // onde começam as posições livres que vão até o fim do diretório
        for i in 0..slots {
            match raw[i * 32] {
                0x00 => {
                    tail = if run > 0 { run_start } else { i };
                    if slots - tail >= n {
                        start = Some(tail);
                    }
                    break;
                }
                0xE5 => {
                    if run == 0 {
                        run_start = i;
                    }
                    run += 1;
                    if run == n {
                        start = Some(run_start);
                        break;
                    }
                }
                _ => run = 0,
            }
            if i + 1 == slots {
                tail = if run > 0 { run_start } else { slots };
            }
        }
        let start = match start {
            Some(s) => s,
            None => {
                // Diretório cheio: acrescenta clusters zerados até caber.
                let per = self.cluster_bytes() / 32;
                let need = tail + n;
                let mut have = slots;
                let mut chain = self.dir_clusters(dir)?;
                while have < need {
                    let new = self.find_free(1)?[0];
                    let zero = alloc::vec![0u8; self.cluster_bytes()];
                    self.write_sectors(self.cluster_lba(new), &zero)?;
                    let last = *chain.last().unwrap();
                    self.write_fat_entries(&[(last, new), (new, EOC)])?;
                    self.update_fsinfo(-1, new + 1)?;
                    chain.push(new);
                    have += per;
                }
                tail
            }
        };
        for (i, e) in entries.iter().enumerate() {
            self.patch_dir(dir, (start + i) * 32, e)?;
        }
        Ok(())
    }

    /// Monta as entradas de um nome novo em `dir`: [VFAT n .. VFAT 1,] curta. Confere se o nome é
    /// válido e se já não existe (igual, com a caixa) e escolhe um apelido 8.3 único.
    fn new_entries(
        &mut self,
        dir: u32,
        name: &str,
        attr: u8,
        cluster: u32,
        size: u32,
        template: Option<&[u8; 32]>,
    ) -> Result<Vec<[u8; 32]>, &'static str> {
        check_name(name)?;
        let existing = self.scan(dir)?;
        if existing.iter().any(|r| r.entry.name == name) {
            return Err("ja existe");
        }
        let taken = |a: &[u8; 11]| existing.iter().any(|r| &r.short == a);
        let mut out = Vec::new();
        let (short, nt) = match pure_short(name) {
            Some((s, nt)) if !taken(&s) => (s, nt),
            _ => {
                let alias = make_alias(name, &taken).ok_or("sem apelido 8.3 livre para o nome")?;
                let units: Vec<u16> = name.encode_utf16().collect();
                let chk = lfn_checksum(&alias);
                let total = units.len().div_ceil(13);
                for ord in (1..=total).rev() {
                    let mut e = [0u8; 32];
                    e[0] = ord as u8 | if ord == total { 0x40 } else { 0 };
                    e[11] = ATTR_LFN;
                    e[13] = chk;
                    for k in 0..13 {
                        let idx = (ord - 1) * 13 + k;
                        let u = match idx.cmp(&units.len()) {
                            core::cmp::Ordering::Less => units[idx],
                            core::cmp::Ordering::Equal => 0x0000,
                            core::cmp::Ordering::Greater => 0xFFFF,
                        };
                        e[LFN_OFFSETS[k]..LFN_OFFSETS[k] + 2].copy_from_slice(&u.to_le_bytes());
                    }
                    out.push(e);
                }
                (alias, 0)
            }
        };
        let mut e = Self::make_entry(&short, attr, cluster, size);
        e[12] = nt;
        if let Some(t) = template {
            e[13..32].copy_from_slice(&t[13..32]); // horas e datas do original (e o mesmo cluster/tamanho)
        }
        out.push(e);
        Ok(out)
    }

    /// Próximo número livre para nomes "<prefixo>NNNNN.<ext>" na raiz (a caixa conta).
    fn next_number(&mut self, prefix: &str, ext: &str) -> Result<u32, &'static str> {
        let mut max = 0u32;
        for e in self.read_dir(self.root_cluster)? {
            let Some(rest) = e.name.strip_prefix(prefix) else { continue };
            let Some(digits) = rest.strip_suffix(&alloc::format!(".{ext}")) else { continue };
            if let Ok(n) = digits.parse::<u32>() {
                max = max.max(n);
            }
        }
        Ok(max + 1)
    }

    /// Passo 1: escolhe o nome ("scr00007.bmp") e reserva os clusters (só na
    /// memória; nada foi gravado ainda).
    pub fn begin_file(&mut self, prefix: &str, ext: &str, size: usize) -> Result<NewFile, &'static str> {
        let number = self.next_number(prefix, ext)?;
        let name = alloc::format!("{prefix}{number:05}.{ext}");
        let clusters = size.div_ceil(self.cluster_bytes()).max(1);
        let chain = self.find_free(clusters)?;
        Ok(NewFile { chain, name, size, written: 0, number })
    }

    /// Passo 2 (repetir): grava o próximo pedaço (até 64 KiB, em clusters
    /// seguidos) chamando `fill(deslocamento, buffer)` para obter os bytes.
    /// Retorna true quando todo o arquivo já foi gravado.
    pub fn write_chunk(
        &mut self,
        f: &mut NewFile,
        fill: &mut dyn FnMut(usize, &mut [u8]),
    ) -> Result<bool, &'static str> {
        let cb = self.cluster_bytes();
        let first = f.written / cb;
        if first >= f.chain.len() {
            return Ok(true);
        }
        // Junta clusters consecutivos na FAT (fisicamente seguidos) até 128 setores.
        let max_clusters = (CHUNK_SECTORS / self.sectors_per_cluster as u64).max(1) as usize;
        let mut run = 1;
        while run < max_clusters && first + run < f.chain.len() && f.chain[first + run] == f.chain[first + run - 1] + 1 {
            run += 1;
        }
        let mut buf = alloc::vec![0u8; run * cb];
        fill(f.written, &mut buf);
        self.write_sectors(self.cluster_lba(f.chain[first]), &buf)?;
        f.written += run * cb;
        Ok(f.written >= f.size)
    }

    /// Passo 3: grava a corrente na FAT, cria a entrada na raiz e atualiza o FSInfo.
    pub fn finish_file(&mut self, f: &NewFile) -> Result<(), &'static str> {
        self.finish_file_in(self.root_cluster, f)
    }

    /// Como `finish_file`, mas no diretório `dir`. Arquivo vazio não tem corrente.
    pub fn finish_file_in(&mut self, dir: u32, f: &NewFile) -> Result<(), &'static str> {
        let n = f.chain.len();
        if n > 0 {
            let entries: Vec<(u32, u32)> =
                (0..n).map(|i| (f.chain[i], if i + 1 < n { f.chain[i + 1] } else { EOC })).collect();
            self.write_fat_entries(&entries)?;
        }
        let first = f.chain.first().copied().unwrap_or(0);
        let entries = self.new_entries(dir, &f.name, 0x20, first, f.size as u32, None)?;
        self.put_entries(dir, &entries)?;
        if n > 0 {
            self.update_fsinfo(-(n as i64), f.chain[n - 1] + 1)?;
        }
        Ok(())
    }

    /// Nome do arquivo novo, como aparece no cartão ("scr00007.bmp").
    pub fn file_name(f: &NewFile) -> String {
        f.name.clone()
    }

    // ------------------------------------------- operações de arquivo (gerenciador)
    //
    // Nomes longos (VFAT) e caixa preservada. Ao apagar ou mover um arquivo, as entradas VFAT dele
    // são apagadas junto.

    /// Procura `name` (igual, a caixa conta) no diretório `dir`.
    pub fn find_entry(&mut self, dir: u32, name: &str) -> Result<Option<Found>, &'static str> {
        Ok(self.scan(dir)?.into_iter().find(|r| r.entry.name == name).map(|r| Found {
            entry: r.entry,
            raw: r.raw,
            first_idx: r.first_idx,
            idx: r.idx,
        }))
    }

    /// Clusters de um diretório, em ordem.
    fn dir_clusters(&mut self, first: u32) -> Result<Vec<u32>, &'static str> {
        let mut v = alloc::vec![first];
        while let Some(n) = self.next_cluster(*v.last().unwrap())? {
            v.push(n);
            if v.len() > 1 << 16 {
                return Err("diretorio corrompido");
            }
        }
        Ok(v)
    }

    /// Sobrescreve bytes (dentro de um mesmo setor) numa posição do diretório.
    fn patch_dir(&mut self, dir: u32, byte_off: usize, data: &[u8]) -> Result<(), &'static str> {
        let cb = self.cluster_bytes();
        let chain = self.dir_clusters(dir)?;
        let c = *chain.get(byte_off / cb).ok_or("fora do diretorio")?;
        let within = byte_off % cb;
        let lba = self.cluster_lba(c) + (within / SECTOR) as u64;
        let mut buf = [0u8; SECTOR];
        self.read_sector(lba, &mut buf)?;
        let o = within % SECTOR;
        buf[o..o + data.len()].copy_from_slice(data);
        self.write_sectors(lba, &buf)
    }

    /// Apaga a entrada (e as entradas de nome longo que a precedem) do diretório.
    fn mark_deleted(&mut self, dir: u32, f: &Found) -> Result<(), &'static str> {
        for i in f.first_idx..=f.idx {
            self.patch_dir(dir, i * 32, &[0xE5])?;
        }
        Ok(())
    }

    /// Devolve à FAT todos os clusters da corrente que começa em `first`.
    fn free_chain(&mut self, first: u32) -> Result<(), &'static str> {
        let mut chain = alloc::vec![first];
        while let Some(n) = self.next_cluster(*chain.last().unwrap())? {
            chain.push(n);
            if chain.len() as u32 > self.total_clusters {
                return Err("corrente da FAT corrompida");
            }
        }
        let entries: Vec<(u32, u32)> = chain.iter().map(|&c| (c, 0)).collect();
        self.write_fat_entries(&entries)?;
        self.update_fsinfo(chain.len() as i64, first)
    }

    fn make_entry(name83: &[u8; 11], attr: u8, cluster: u32, size: u32) -> [u8; 32] {
        let mut e = [0u8; 32];
        e[..11].copy_from_slice(name83);
        e[11] = attr;
        let (date, time) = fat_time();
        for off in [14, 22] {
            e[off..off + 2].copy_from_slice(&time.to_le_bytes());
        }
        for off in [16, 18, 24] {
            e[off..off + 2].copy_from_slice(&date.to_le_bytes());
        }
        e[20..22].copy_from_slice(&((cluster >> 16) as u16).to_le_bytes());
        e[26..28].copy_from_slice(&(cluster as u16).to_le_bytes());
        e[28..32].copy_from_slice(&size.to_le_bytes());
        e
    }

    /// Cria o arquivo `name` com o conteúdo `data` no diretório `dir`.
    pub fn create_file(&mut self, dir: u32, name: &str, data: &[u8]) -> Result<(), &'static str> {
        check_name(name)?;
        if self.find_entry(dir, name)?.is_some() {
            return Err("ja existe");
        }
        let size = data.len();
        let chain = if size == 0 { Vec::new() } else { self.find_free(size.div_ceil(self.cluster_bytes()))? };
        let mut f = NewFile { chain, name: String::from(name), size, written: 0, number: 0 };
        while f.written < size {
            self.write_chunk(&mut f, &mut |off, buf| {
                let n = data.len().saturating_sub(off).min(buf.len());
                buf[..n].copy_from_slice(&data[off..off + n]);
            })?;
        }
        self.finish_file_in(dir, &f)
    }

    /// Cria o diretório `name` dentro de `parent`.
    pub fn mkdir(&mut self, parent: u32, name: &str) -> Result<(), &'static str> {
        check_name(name)?;
        if self.find_entry(parent, name)?.is_some() {
            return Err("ja existe");
        }
        let c = self.find_free(1)?[0];
        let entries = self.new_entries(parent, name, ATTR_DIR, c, 0, None)?;
        let mut data = alloc::vec![0u8; self.cluster_bytes()];
        let dot = Self::make_entry(b".          ", ATTR_DIR, c, 0);
        // O ".." de um filho da raiz aponta para o cluster 0.
        let up = if parent == self.root_cluster { 0 } else { parent };
        let dotdot = Self::make_entry(b"..         ", ATTR_DIR, up, 0);
        data[..32].copy_from_slice(&dot);
        data[32..64].copy_from_slice(&dotdot);
        self.write_sectors(self.cluster_lba(c), &data)?;
        self.write_fat_entries(&[(c, EOC)])?;
        self.put_entries(parent, &entries)?;
        self.update_fsinfo(-1, c + 1)
    }

    /// Apaga um arquivo, ou um diretório VAZIO.
    pub fn remove(&mut self, dir: u32, f: &Found) -> Result<(), &'static str> {
        if f.entry.is_dir && !self.read_dir(f.entry.cluster)?.is_empty() {
            return Err("diretorio nao esta vazio");
        }
        if f.entry.cluster >= 2 {
            self.free_chain(f.entry.cluster)?;
        }
        self.mark_deleted(dir, f)
    }

    /// Move/renomeia sem copiar dados: cria a entrada nova apontando para a mesma corrente
    /// e só então apaga a antiga.
    pub fn rename(&mut self, src_dir: u32, f: &Found, dst_dir: u32, dst_name: &str) -> Result<(), &'static str> {
        let e = &f.raw;
        let cluster = ((u16_at(e, 20) as u32) << 16) | u16_at(e, 26) as u32;
        let entries = self.new_entries(dst_dir, dst_name, e[11], cluster, u32_at(e, 28), Some(&f.raw))?;
        self.put_entries(dst_dir, &entries)?;
        self.mark_deleted(src_dir, f)?;
        if f.entry.is_dir && src_dir != dst_dir {
            // O ".." (segunda entrada do próprio diretório) passa a apontar para o pai novo.
            let up = if dst_dir == self.root_cluster { 0 } else { dst_dir };
            self.patch_dir(f.entry.cluster, 32 + 20, &((up >> 16) as u16).to_le_bytes())?;
            self.patch_dir(f.entry.cluster, 32 + 26, &(up as u16).to_le_bytes())?;
        }
        Ok(())
    }

    /// (clusters livres, clusters no volume).
    pub fn usage(&mut self) -> Result<(u32, u32), &'static str> {
        if let Some(lba) = self.fsinfo_lba {
            let mut s = [0u8; SECTOR];
            self.read_sector(lba, &mut s)?;
            let free = u32_at(&s, 488);
            if u32_at(&s, 0) == 0x4161_5252 && free != 0xFFFF_FFFF && free <= self.total_clusters {
                return Ok((free, self.total_clusters));
            }
        }
        let mut free = 0u32;
        let mut buf = [0u8; SECTOR];
        let mut loaded = u64::MAX;
        for c in 2..self.total_clusters + 2 {
            let lba = self.fat_lba + (c as u64 * 4) / SECTOR as u64;
            if lba != loaded {
                self.read_sector(lba, &mut buf)?;
                loaded = lba;
            }
            if u32_at(&buf, ((c as u64 * 4) % SECTOR as u64) as usize) & 0x0FFF_FFFF == 0 {
                free += 1;
            }
        }
        Ok((free, self.total_clusters))
    }

    /// Tamanho de um cluster em bytes.
    pub fn bytes_per_cluster(&self) -> usize {
        self.cluster_bytes()
    }
}

/// Uma entrada localizada no diretório (posições em entradas de 32 bytes).
pub struct Found {
    pub entry: DirEntry,
    pub raw: [u8; 32],
    /// Primeira entrada do grupo (nome longo + curto) e a entrada curta.
    first_idx: usize,
    idx: usize,
}

/// Uma entrada lida por `scan`.
struct Raw {
    entry: DirEntry,
    raw: [u8; 32],
    /// Os 11 bytes do nome curto (o apelido 8.3).
    short: [u8; 11],
    first_idx: usize,
    idx: usize,
}

/// Onde ficam os 13 caracteres UTF-16 dentro de uma entrada VFAT.
const LFN_OFFSETS: [usize; 13] = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
const NT_LOWER_BASE: u8 = 0x08;
const NT_LOWER_EXT: u8 = 0x10;

/// Checksum que liga as entradas VFAT à entrada curta.
fn lfn_checksum(short: &[u8; 11]) -> u8 {
    short.iter().fold(0u8, |sum, &b| sum.rotate_right(1).wrapping_add(b))
}

/// Junta as entradas VFAT que vêm antes da entrada curta (em ordem inversa, do fim do nome ao começo).
struct LfnAcc {
    units: [u16; 260],
    /// Bit n = apareceu a entrada de ordem n.
    mask: u32,
    max: usize,
    chk: u8,
    ok: bool,
    first: Option<usize>,
}

impl LfnAcc {
    fn new() -> Self {
        Self { units: [0; 260], mask: 0, max: 0, chk: 0, ok: true, first: None }
    }

    fn push(&mut self, idx: usize, e: &[u8]) {
        let ord = (e[0] & 0x1F) as usize;
        if e[0] & 0x40 != 0 {
            *self = Self::new();
            self.max = ord;
            self.chk = e[13];
            self.first = Some(idx);
        } else if self.first.is_none() {
            self.first = Some(idx);
            self.ok = false; // começou no meio: grupo incompleto
        }
        if ord == 0 || ord > 20 || ord > self.max || e[13] != self.chk {
            self.ok = false;
            return;
        }
        for (k, &off) in LFN_OFFSETS.iter().enumerate() {
            self.units[(ord - 1) * 13 + k] = u16_at(e, off);
        }
        self.mask |= 1 << ord;
    }

    /// O nome longo, se o grupo está completo e bate com o checksum do nome curto.
    fn name_for(&self, short: &[u8; 11]) -> Option<String> {
        if !self.ok || self.max == 0 || self.mask != ((1u32 << (self.max + 1)) - 2) || self.chk != lfn_checksum(short) {
            return None;
        }
        let units = &self.units[..self.max * 13];
        let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
        let name: String = char::decode_utf16(units[..end].iter().copied()).map(|r| r.unwrap_or('?')).collect();
        (!name.is_empty()).then_some(name)
    }
}

/// O nome é aceito? (até 255 caracteres, sem `/ \ : * ? " < > |` nem controles, sem terminar em
/// espaço ou ponto, e não é "." nem "..").
fn check_name(name: &str) -> Result<(), &'static str> {
    let bad = name.is_empty()
        || name == "."
        || name == ".."
        || name.encode_utf16().count() > 255
        || name.ends_with([' ', '.'])
        || name.chars().any(|c| (c as u32) < 0x20 || "/\\:*?\"<>|".contains(c));
    if bad { Err("nome invalido") } else { Ok(()) }
}

fn short_char_ok(c: u8) -> bool {
    c.is_ascii_alphanumeric() || b"!#$%&'()-@^_`{}~".contains(&c)
}

/// Nome que cabe em 8.3 numa caixa só (base e extensão, cada uma toda minúscula ou toda
/// maiúscula): os 11 bytes (maiúsculos) e os flags NT que devolvem a caixa.
fn pure_short(name: &str) -> Option<([u8; 11], u8)> {
    let (base, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i + 1..]),
        _ => (name, ""),
    };
    if base.is_empty() || base.len() > 8 || ext.len() > 3 || name.ends_with('.') {
        return None;
    }
    let part = |s: &str| -> Option<bool> {
        if !s.bytes().all(short_char_ok) {
            return None;
        }
        let (lo, up) = (s.bytes().any(|c| c.is_ascii_lowercase()), s.bytes().any(|c| c.is_ascii_uppercase()));
        if lo && up { None } else { Some(lo) }
    };
    let (lo_base, lo_ext) = (part(base)?, part(ext)?);
    let mut out = [b' '; 11];
    for (i, b) in base.bytes().enumerate() {
        out[i] = b.to_ascii_uppercase();
    }
    for (i, b) in ext.bytes().enumerate() {
        out[8 + i] = b.to_ascii_uppercase();
    }
    let nt = if lo_base { NT_LOWER_BASE } else { 0 } | if lo_ext { NT_LOWER_EXT } else { 0 };
    Some((out, nt))
}

/// Apelido 8.3 único para um nome longo: "BASE~N.EXT" (BASE = até 6 letras/números do nome).
fn make_alias(name: &str, taken: &dyn Fn(&[u8; 11]) -> bool) -> Option<[u8; 11]> {
    let (base, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i + 1..]),
        _ => (name, ""),
    };
    let clean = |s: &str, max: usize| -> Vec<u8> {
        s.bytes().filter(|&c| c.is_ascii() && short_char_ok(c)).map(|c| c.to_ascii_uppercase()).take(max).collect()
    };
    let ext = clean(ext, 3);
    let mut base = clean(base, 6);
    if base.is_empty() {
        base.push(b'_');
    }
    for n in 1..=9999u32 {
        let tail = alloc::format!("~{n}");
        let keep = base.len().min(8 - tail.len());
        let mut a = [b' '; 11];
        a[..keep].copy_from_slice(&base[..keep]);
        a[keep..keep + tail.len()].copy_from_slice(tail.as_bytes());
        a[8..8 + ext.len()].copy_from_slice(&ext);
        if !taken(&a) {
            return Some(a);
        }
    }
    None
}

/// Nome curto de uma entrada de diretório, com a caixa dos flags NT ("calc", "Readme" não: só
/// minúsculas inteiras por parte).
fn short_name(e: &[u8]) -> String {
    let base = core::str::from_utf8(&e[0..8]).unwrap_or("?").trim_end();
    let ext = core::str::from_utf8(&e[8..11]).unwrap_or("").trim_end();
    let mut name = String::new();
    name.push_str(&if e[12] & NT_LOWER_BASE != 0 { base.to_ascii_lowercase() } else { String::from(base) });
    if !ext.is_empty() {
        name.push('.');
        name.push_str(&if e[12] & NT_LOWER_EXT != 0 { ext.to_ascii_lowercase() } else { String::from(ext) });
    }
    name
}
