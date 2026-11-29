//! FAT32: leitura e criação de arquivos novos na raiz (ainda sem apagar nem
//! sobrescrever arquivos existentes).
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
use alloc::string::{String, ToString};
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
    name83: [u8; 11],
    /// Tamanho do arquivo em bytes.
    pub size: usize,
    /// Quantos bytes já foram gravados nos clusters.
    pub written: usize,
    /// Número usado no nome (SCR00007.BMP -> 7).
    pub number: u32,
}

const EOC: u32 = 0x0FFF_FFFF;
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
        let mut out = Vec::new();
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
                out.extend_from_slice(&s);
            }
            cluster = self.next_cluster(c)?;
        }
        Ok(out)
    }

    pub fn read_dir(&mut self, cluster: u32) -> Result<Vec<DirEntry>, &'static str> {
        let raw = self.read_chain(cluster, 1 << 20)?;
        let mut entries = Vec::new();
        for e in raw.chunks_exact(32) {
            match e[0] {
                0x00 => break,       // fim do diretório
                0xE5 => continue,    // apagado
                _ => {}
            }
            let attr = e[11];
            if attr == ATTR_LFN || attr & ATTR_VOLUME != 0 {
                continue; // nome longo (VFAT) ou rótulo do volume
            }
            let name = short_name(e);
            if name == "." || name == ".." {
                continue;
            }
            entries.push(DirEntry {
                name,
                is_dir: attr & ATTR_DIR != 0,
                cluster: ((u16_at(e, 20) as u32) << 16) | u16_at(e, 26) as u32,
                size: u32_at(e, 28),
            });
        }
        Ok(entries)
    }

    /// Encontra um caminho como "/BIN/HELLO" (nomes 8.3, sem diferenciar maiúsculas).
    pub fn lookup(&mut self, path: &str) -> Result<DirEntry, &'static str> {
        let mut cur = DirEntry { name: "/".into(), is_dir: true, cluster: self.root_cluster, size: 0 };
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if !cur.is_dir {
                return Err("nao e um diretorio");
            }
            let entries = self.read_dir(cur.cluster)?;
            cur = entries
                .into_iter()
                .find(|e| e.name.eq_ignore_ascii_case(part))
                .ok_or("arquivo nao encontrado")?;
        }
        Ok(cur)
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

    /// Põe uma entrada de 32 bytes no diretório `dir`, numa posição livre; se o
    /// diretório estiver cheio, acrescenta um cluster a ele.
    fn add_dir_entry(&mut self, dir: u32, entry: &[u8; 32]) -> Result<(), &'static str> {
        let mut cluster = dir;
        let mut hops = 0u32;
        loop {
            self.check_cluster(cluster)?;
            hops += 1;
            if hops > self.total_clusters {
                return Err("diretorio circular");
            }
            let lba0 = self.cluster_lba(cluster);
            for s in 0..self.sectors_per_cluster as u64 {
                let mut buf = [0u8; SECTOR];
                self.read_sector(lba0 + s, &mut buf)?;
                // 0x00 = livre e fim do diretório; 0xE5 = apagada (pode reaproveitar).
                if let Some(i) = (0..SECTOR / 32).find(|&i| matches!(buf[i * 32], 0x00 | 0xE5)) {
                    buf[i * 32..i * 32 + 32].copy_from_slice(entry);
                    return self.write_sectors(lba0 + s, &buf);
                }
            }
            match self.next_cluster(cluster)? {
                Some(next) => cluster = next,
                None => break,
            }
        }
        // Diretório cheio: um cluster novo, zerado, com a entrada no começo.
        let new = self.find_free(1)?[0];
        let mut data = alloc::vec![0u8; self.cluster_bytes()];
        data[..32].copy_from_slice(entry);
        self.write_sectors(self.cluster_lba(new), &data)?;
        self.write_fat_entries(&[(cluster, new), (new, EOC)])?;
        self.update_fsinfo(-1, new + 1)
    }

    /// Próximo número livre para nomes "<prefixo>NNNNN.<ext>" na raiz.
    fn next_number(&mut self, prefix: &str, ext: &str) -> Result<u32, &'static str> {
        let mut max = 0u32;
        for e in self.read_dir(self.root_cluster)? {
            let name = e.name.to_ascii_uppercase();
            let Some(rest) = name.strip_prefix(prefix) else { continue };
            let Some(digits) = rest.strip_suffix(&alloc::format!(".{ext}")) else { continue };
            if let Ok(n) = digits.parse::<u32>() {
                max = max.max(n);
            }
        }
        Ok(max + 1)
    }

    /// Passo 1: escolhe o nome ("SCR00007.BMP") e reserva os clusters (só na
    /// memória; nada foi gravado ainda).
    pub fn begin_file(&mut self, prefix: &str, ext: &str, size: usize) -> Result<NewFile, &'static str> {
        let number = self.next_number(prefix, ext)?;
        let mut name83 = [b' '; 11];
        let base = alloc::format!("{prefix}{number:05}");
        for (i, b) in base.bytes().take(8).enumerate() {
            name83[i] = b.to_ascii_uppercase();
        }
        for (i, b) in ext.bytes().take(3).enumerate() {
            name83[8 + i] = b.to_ascii_uppercase();
        }
        let clusters = size.div_ceil(self.cluster_bytes()).max(1);
        let chain = self.find_free(clusters)?;
        Ok(NewFile { chain, name83, size, written: 0, number })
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
        self.add_dir_entry(dir, &Self::make_entry(&f.name83, 0x20, first, f.size as u32))?;
        if n > 0 {
            self.update_fsinfo(-(n as i64), f.chain[n - 1] + 1)?;
        }
        Ok(())
    }

    /// Nome do arquivo novo, como aparece no cartão ("SCR00007.BMP").
    pub fn file_name(f: &NewFile) -> String {
        let base = String::from_utf8_lossy(&f.name83[..8]).trim_end().to_string();
        let ext = String::from_utf8_lossy(&f.name83[8..]).trim_end().to_string();
        alloc::format!("{base}.{ext}")
    }

    // ------------------------------------------- operações de arquivo (gerenciador)
    //
    // Só nomes 8.3 (maiúsculas): o LeanOS ainda não escreve nomes longos (VFAT). Ao apagar ou
    // mover um arquivo que TEM nome longo, as entradas VFAT dele são apagadas junto.

    /// Procura `name` (sem diferenciar maiúsculas) no diretório `dir`.
    pub fn find_entry(&mut self, dir: u32, name: &str) -> Result<Option<Found>, &'static str> {
        let raw = self.read_chain(dir, 1 << 20)?;
        let mut lfn_start: Option<usize> = None;
        for (i, e) in raw.chunks_exact(32).enumerate() {
            match e[0] {
                0x00 => break,
                0xE5 => {
                    lfn_start = None;
                    continue;
                }
                _ => {}
            }
            let attr = e[11];
            if attr == ATTR_LFN {
                lfn_start.get_or_insert(i);
                continue;
            }
            let first = lfn_start.take().unwrap_or(i);
            if attr & ATTR_VOLUME != 0 {
                continue;
            }
            let short = short_name(e);
            if short == "." || short == ".." || !short.eq_ignore_ascii_case(name) {
                continue;
            }
            let mut r = [0u8; 32];
            r.copy_from_slice(e);
            return Ok(Some(Found {
                entry: DirEntry {
                    name: short,
                    is_dir: attr & ATTR_DIR != 0,
                    cluster: ((u16_at(e, 20) as u32) << 16) | u16_at(e, 26) as u32,
                    size: u32_at(e, 28),
                },
                raw: r,
                first_idx: first,
                idx: i,
            }));
        }
        Ok(None)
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
        // Data/hora fixas (o LeanOS ainda não tem relógio): 2026-11-28 12:00.
        let date: u16 = ((2026 - 1980) << 9) | (11 << 5) | 28;
        let time: u16 = 12 << 11;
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
        let name83 = name83(name).ok_or("nome invalido (use NOME.EXT, 8.3)")?;
        if self.find_entry(dir, name)?.is_some() {
            return Err("ja existe");
        }
        let size = data.len();
        let chain = if size == 0 { Vec::new() } else { self.find_free(size.div_ceil(self.cluster_bytes()))? };
        let mut f = NewFile { chain, name83, size, written: 0, number: 0 };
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
        let name83 = name83(name).ok_or("nome invalido (use NOME ou NOME.EXT, 8.3)")?;
        if self.find_entry(parent, name)?.is_some() {
            return Err("ja existe");
        }
        let c = self.find_free(1)?[0];
        let mut data = alloc::vec![0u8; self.cluster_bytes()];
        let dot = Self::make_entry(b".          ", ATTR_DIR, c, 0);
        // O ".." de um filho da raiz aponta para o cluster 0.
        let up = if parent == self.root_cluster { 0 } else { parent };
        let dotdot = Self::make_entry(b"..         ", ATTR_DIR, up, 0);
        data[..32].copy_from_slice(&dot);
        data[32..64].copy_from_slice(&dotdot);
        self.write_sectors(self.cluster_lba(c), &data)?;
        self.write_fat_entries(&[(c, EOC)])?;
        self.add_dir_entry(parent, &Self::make_entry(&name83, ATTR_DIR, c, 0))?;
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
        let n83 = name83(dst_name).ok_or("nome invalido (use NOME.EXT, 8.3)")?;
        if self.find_entry(dst_dir, dst_name)?.is_some() {
            return Err("ja existe");
        }
        let mut e = f.raw;
        e[..11].copy_from_slice(&n83);
        self.add_dir_entry(dst_dir, &e)?;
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

/// "NOME.EXT" -> 11 bytes "NOME    EXT" em maiúsculas (None se não for um nome 8.3 válido).
pub fn name83(name: &str) -> Option<[u8; 11]> {
    let (base, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let ok = |s: &str| s.bytes().all(|c| c.is_ascii_alphanumeric() || b"!#$%&'()-@^_`{}~".contains(&c));
    if base.is_empty() || base.len() > 8 || ext.len() > 3 || !ok(base) || !ok(ext) {
        return None;
    }
    let mut out = [b' '; 11];
    for (i, b) in base.bytes().enumerate() {
        out[i] = b.to_ascii_uppercase();
    }
    for (i, b) in ext.bytes().enumerate() {
        out[8 + i] = b.to_ascii_uppercase();
    }
    Some(out)
}

/// Nome curto de uma entrada de diretório ("NOME.EXT").
fn short_name(e: &[u8]) -> String {
    let base = core::str::from_utf8(&e[0..8]).unwrap_or("?").trim_end();
    let ext = core::str::from_utf8(&e[8..11]).unwrap_or("").trim_end();
    let mut name = String::from(base);
    if !ext.is_empty() {
        name.push('.');
        name.push_str(ext);
    }
    name
}
