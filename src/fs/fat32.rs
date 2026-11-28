//! Leitor de FAT32 (somente leitura, por enquanto).
//!
//! Estrutura de um volume FAT32:
//!   [setor de boot/BPB][setores reservados][FAT 1][FAT 2][área de dados...]
//! A área de dados é dividida em "clusters". Arquivos e diretórios são
//! correntes de clusters; a FAT é uma tabela onde FAT[n] = próximo cluster
//! depois de n (ou >= 0x0FFFFFF8 = fim da corrente).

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
}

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
        if spc == 0 || fat_size == 0 {
            return Err("BPB invalido (nao e FAT32?)");
        }
        let label = String::from_utf8_lossy(&s[71..82]).trim_end().into();
        Ok(Self {
            dev,
            sectors_per_cluster: spc,
            fat_lba: part_lba + reserved,
            data_lba: part_lba + reserved + nfats * fat_size,
            root_cluster,
            label,
            fat_cache: None,
        })
    }

    fn cluster_lba(&self, cluster: u32) -> u64 {
        self.data_lba + (cluster as u64 - 2) * self.sectors_per_cluster as u64
    }

    fn next_cluster(&mut self, cluster: u32) -> Result<Option<u32>, &'static str> {
        let offset = cluster as u64 * 4;
        let lba = self.fat_lba + offset / SECTOR as u64;
        if self.fat_cache.as_ref().is_none_or(|(l, _)| *l != lba) {
            let mut s = [0u8; SECTOR];
            self.dev.read(lba, &mut s).map_err(|_| "erro lendo a FAT")?;
            self.fat_cache = Some((lba, s));
        }
        let s = &self.fat_cache.as_ref().unwrap().1;
        let next = u32_at(s, (offset % SECTOR as u64) as usize) & 0x0FFF_FFFF;
        Ok(if (2..0x0FFF_FFF8).contains(&next) { Some(next) } else { None })
    }

    /// Lê uma corrente de clusters inteira (até `limit` bytes).
    fn read_chain(&mut self, first: u32, limit: usize) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        let mut cluster = Some(first);
        let mut s = [0u8; SECTOR];
        while let Some(c) = cluster {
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
            let base = core::str::from_utf8(&e[0..8]).unwrap_or("?").trim_end();
            let ext = core::str::from_utf8(&e[8..11]).unwrap_or("").trim_end();
            if base == "." || base == ".." {
                continue;
            }
            let mut name = String::from(base);
            if !ext.is_empty() {
                name.push('.');
                name.push_str(ext);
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
        if entry.is_dir {
            return Err("e um diretorio");
        }
        if entry.size == 0 {
            return Ok(Vec::new());
        }
        let mut data = self.read_chain(entry.cluster, entry.size as usize)?;
        data.truncate(entry.size as usize);
        Ok(data)
    }

    pub fn root(&self) -> u32 {
        self.root_cluster
    }
}
