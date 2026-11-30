//! Inclui o FAT32 original e troca so o dispositivo de blocos por um disco em memoria
//! que RECUSA (e registra) qualquer acesso fora do volume.
#![allow(dead_code)]
extern crate alloc;
pub mod fs {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[derive(Debug)]
    pub enum SdError {
        OutOfRange,
    }

    pub trait BlockDevice {
        fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError>;
        fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError>;
    }

    #[derive(Clone)]
    pub struct MemDisk {
        pub bytes: Rc<RefCell<Vec<u8>>>,
        pub oob: Rc<Cell<u32>>,
    }
    impl MemDisk {
        pub fn new(sectors: usize) -> Self {
            Self { bytes: Rc::new(RefCell::new(vec![0; sectors * 512])), oob: Rc::new(Cell::new(0)) }
        }
    }
    impl BlockDevice for MemDisk {
        fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
            let b = self.bytes.borrow();
            let o = (lba as usize).checked_mul(512).filter(|o| o + 512 <= b.len());
            let Some(o) = o else {
                self.oob.set(self.oob.get() + 1);
                return Err(SdError::OutOfRange);
            };
            buf.copy_from_slice(&b[o..o + 512]);
            Ok(())
        }
        fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError> {
            let mut b = self.bytes.borrow_mut();
            let o = (lba as usize).checked_mul(512).filter(|o| o + data.len() <= b.len());
            let Some(o) = o else {
                self.oob.set(self.oob.get() + 1);
                return Err(SdError::OutOfRange);
            };
            b[o..o + data.len()].copy_from_slice(data);
            Ok(())
        }
    }

    #[path = "../../../../src/fs/fat32.rs"]
    pub mod fat32;
}

#[cfg(test)]
mod tests {
    use super::fs::{fat32::Fat32, MemDisk};

    const RESERVED: usize = 32;
    const FAT_SECTORS: usize = 8;
    const CLUSTERS: usize = 1000;
    const TOTAL: usize = RESERVED + 2 * FAT_SECTORS + CLUSTERS;
    const DATA: usize = (RESERVED + 2 * FAT_SECTORS) * 512;

    fn p16(b: &mut [u8], o: usize, v: u16) {
        b[o..o + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn p32(b: &mut [u8], o: usize, v: u32) {
        b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn fat_off(c: u32) -> usize {
        RESERVED * 512 + c as usize * 4
    }

    /// Disco FAT32 valido e vazio (sem MBR): 1 setor/cluster, raiz no cluster 2.
    fn blank() -> MemDisk {
        let d = MemDisk::new(TOTAL);
        {
            let mut b = d.bytes.borrow_mut();
            p16(&mut b, 11, 512);
            b[13] = 1;
            p16(&mut b, 14, RESERVED as u16);
            b[16] = 2;
            p32(&mut b, 32, TOTAL as u32);
            p32(&mut b, 36, FAT_SECTORS as u32);
            p32(&mut b, 44, 2);
            b[82..87].copy_from_slice(b"FAT32");
            b[510] = 0x55;
            b[511] = 0xAA;
            for f in 0..2 {
                let base = (RESERVED + f * FAT_SECTORS) * 512;
                p32(&mut b, base, 0x0FFF_FFF8);
                p32(&mut b, base + 4, 0x0FFF_FFFF);
                p32(&mut b, base + 8, 0x0FFF_FFFF); // raiz
            }
        }
        d
    }
    fn patch(d: &MemDisk, f: impl FnOnce(&mut [u8])) {
        f(&mut d.bytes.borrow_mut());
    }
    fn set_fat(d: &MemDisk, c: u32, v: u32) {
        patch(d, |b| {
            p32(b, fat_off(c), v);
            p32(b, fat_off(c) + FAT_SECTORS * 512, v);
        });
    }

    /// Disco com /A.TXT de 3 clusters; devolve (disco, primeiro cluster, dados).
    fn with_file() -> (MemDisk, u32, Vec<u8>) {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).expect("mount");
        let data: Vec<u8> = (0..3 * 512).map(|i| (i % 251) as u8).collect();
        let root = fs.root();
        fs.create_file(root, "A.TXT", &data).expect("create");
        let first = fs.lookup("/A.TXT").unwrap().cluster;
        (d, first, data)
    }

    #[test]
    fn valid_disk_roundtrip() {
        let (d, _, data) = with_file();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let e = fs.lookup("/A.TXT").unwrap();
        assert_eq!(fs.read_file(&e).unwrap(), data);
        assert_eq!(fs.read_file_upto(&e, 100).unwrap(), data[..100]);
        assert_eq!(d.oob.get(), 0);
    }

    #[test]
    fn invalid_bpb_is_rejected_without_io_outside_volume() {
        let cases: Vec<(&str, Box<dyn Fn(&mut [u8])>)> = vec![
            ("spc 0", Box::new(|b| b[13] = 0)),
            ("spc 3", Box::new(|b| b[13] = 3)),
            ("spc 255", Box::new(|b| b[13] = 255)),
            ("nfats 0", Box::new(|b| b[16] = 0)),
            ("nfats 200", Box::new(|b| b[16] = 200)),
            ("reservados 0", Box::new(|b| p16(b, 14, 0))),
            ("fat_size 0", Box::new(|b| p32(b, 36, 0))),
            ("fat pequena", Box::new(|b| p32(b, 36, 1))),
            ("fat enorme", Box::new(|b| p32(b, 36, 0x7FFF_FFFF))),
            ("total pequeno", Box::new(|b| p32(b, 32, 10))),
            ("raiz 0", Box::new(|b| p32(b, 44, 0))),
            ("raiz 1", Box::new(|b| p32(b, 44, 1))),
            ("raiz fora", Box::new(|b| p32(b, 44, 0x0FFF_FFF0))),
            ("setor diferente de 512", Box::new(|b| p16(b, 11, 1024))),
        ];
        for (name, f) in cases {
            let d = blank();
            patch(&d, |b| f(b));
            assert!(Fat32::mount(d.clone()).is_err(), "BPB {name} foi aceito");
            assert_eq!(d.oob.get(), 0, "BPB {name}: acesso fora do volume");
        }
    }

    fn read_a(d: &MemDisk) -> Result<Vec<u8>, &'static str> {
        let mut fs = Fat32::mount(d.clone())?;
        let e = fs.lookup("/A.TXT")?;
        fs.read_file(&e)
    }

    #[test]
    fn reserved_and_bad_clusters_in_chain_are_errors() {
        for bad in [0u32, 1, 0x0FFF_FFF7, 5000, 0x0FFF_FF00] {
            let (d, first, _) = with_file();
            set_fat(&d, first, bad);
            assert!(read_a(&d).is_err(), "elo {bad:#x} aceito");
            assert_eq!(d.oob.get(), 0, "elo {bad:#x}: I/O fora do volume");
        }
    }

    #[test]
    fn circular_chain_terminates_with_error() {
        let (d, first, _) = with_file();
        set_fat(&d, first, first); // aponta para si mesmo
        assert!(read_a(&d).is_err());
        let (d, first, _) = with_file();
        let o = fat_off(first);
        let second = u32::from_le_bytes(d.bytes.borrow()[o..o + 4].try_into().unwrap());
        set_fat(&d, second, first); // ciclo de 2
        assert!(read_a(&d).is_err());
    }

    #[test]
    fn short_chain_is_an_error_not_partial_data() {
        let (d, first, _) = with_file();
        set_fat(&d, first, 0x0FFF_FFFF); // termina no 1o cluster; o arquivo diz 1536 bytes
        assert!(read_a(&d).is_err());
    }

    #[test]
    fn first_cluster_out_of_volume_is_rejected() {
        for bad in [0u32, 1, 0x00FF_FFFF] {
            let (d, _, _) = with_file();
            patch(&d, |b| {
                p16(b, DATA + 20, (bad >> 16) as u16);
                p16(b, DATA + 26, bad as u16);
            });
            assert!(read_a(&d).is_err(), "1o cluster {bad:#x} aceito");
            assert_eq!(d.oob.get(), 0);
        }
    }

    #[test]
    fn directory_loop_in_add_dir_entry_terminates() {
        let d = blank();
        // A raiz aponta para si mesma e esta cheia de entradas ocupadas.
        patch(&d, |b| {
            for i in 0..16 {
                b[DATA + i * 32] = b'X';
                b[DATA + i * 32 + 11] = 0x20;
            }
        });
        set_fat(&d, 2, 2);
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        assert!(fs.create_file(root, "B.TXT", b"oi").is_err());
        assert_eq!(d.oob.get(), 0);
    }
}

/// Nomes longos (VFAT), caixa preservada e comparacao igual (como no Unix).
#[cfg(test)]
mod vfat {
    use super::fs::{fat32::Fat32, MemDisk};

    const RESERVED: usize = 32;
    const FAT_SECTORS: usize = 8;
    const CLUSTERS: usize = 1000;
    const TOTAL: usize = RESERVED + 2 * FAT_SECTORS + CLUSTERS;
    const DATA: usize = (RESERVED + 2 * FAT_SECTORS) * 512;

    fn blank() -> MemDisk {
        let d = MemDisk::new(TOTAL);
        {
            let mut b = d.bytes.borrow_mut();
            b[11..13].copy_from_slice(&512u16.to_le_bytes());
            b[13] = 1;
            b[14..16].copy_from_slice(&(RESERVED as u16).to_le_bytes());
            b[16] = 2;
            b[32..36].copy_from_slice(&(TOTAL as u32).to_le_bytes());
            b[36..40].copy_from_slice(&(FAT_SECTORS as u32).to_le_bytes());
            b[44..48].copy_from_slice(&2u32.to_le_bytes());
            b[82..87].copy_from_slice(b"FAT32");
            b[510] = 0x55;
            b[511] = 0xAA;
            for f in 0..2 {
                let base = (RESERVED + f * FAT_SECTORS) * 512;
                b[base..base + 4].copy_from_slice(&0x0FFF_FFF8u32.to_le_bytes());
                b[base + 4..base + 8].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
                b[base + 8..base + 12].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
            }
        }
        d
    }

    fn names(fs: &mut Fat32<MemDisk>) -> Vec<String> {
        let root = fs.root();
        let mut v: Vec<String> = fs.read_dir(root).unwrap().into_iter().map(|e| e.name).collect();
        v.sort();
        v
    }

    fn read(fs: &mut Fat32<MemDisk>, path: &str) -> Vec<u8> {
        let e = fs.lookup(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        fs.read_file(&e).unwrap()
    }

    /// As entradas de 32 bytes da raiz (cluster 2) enquanto nao for 0x00.
    fn root_entries(d: &MemDisk) -> Vec<[u8; 32]> {
        let b = d.bytes.borrow();
        let mut v = Vec::new();
        for i in 0..16 {
            let e: [u8; 32] = b[DATA + i * 32..DATA + i * 32 + 32].try_into().unwrap();
            if e[0] == 0 {
                break;
            }
            v.push(e);
        }
        v
    }

    #[test]
    fn names_are_case_sensitive() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        fs.create_file(root, "Leia.txt", b"A").unwrap();
        fs.create_file(root, "leia.txt", b"B").unwrap();
        fs.create_file(root, "LEIA.TXT", b"C").unwrap();
        assert_eq!(names(&mut fs), ["LEIA.TXT", "Leia.txt", "leia.txt"]);
        assert_eq!(read(&mut fs, "/Leia.txt"), b"A");
        assert_eq!(read(&mut fs, "/leia.txt"), b"B");
        assert_eq!(read(&mut fs, "/LEIA.TXT"), b"C");
        assert!(fs.lookup("/LEIA.txt").is_err(), "caixa diferente nao pode achar");
        assert!(fs.create_file(root, "leia.txt", b"x").is_err(), "nome igual ja existe");
        assert_eq!(d.oob.get(), 0);
    }

    #[test]
    fn lowercase_8_3_uses_nt_flags_without_long_entries() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        fs.create_file(root, "calc", b"1").unwrap();
        fs.create_file(root, "readme.md", b"2").unwrap();
        let e = root_entries(&d);
        assert_eq!(e.len(), 2, "so entradas curtas, sem VFAT");
        assert_eq!(&e[0][..11], b"CALC       ");
        assert_eq!(e[0][12], 0x08, "base minuscula");
        assert_eq!(&e[1][..11], b"README  MD ");
        assert_eq!(e[1][12], 0x18, "base e extensao minusculas");
        assert_eq!(names(&mut fs), ["calc", "readme.md"]);
    }

    #[test]
    fn long_and_mixed_case_names_roundtrip() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        let all = ["um-nome-bem-longo-de-arquivo.tar.gz", "Readme", "acai-ção.txt", "arquivo com espaco.txt"];
        for (i, n) in all.iter().enumerate() {
            fs.create_file(root, n, &[i as u8; 700]).unwrap();
        }
        for (i, n) in all.iter().enumerate() {
            assert_eq!(read(&mut fs, &format!("/{n}")), vec![i as u8; 700], "{n}");
        }
        // Cada nome longo tem entradas VFAT (attr 0x0F) e um apelido unico; o checksum bate.
        let e = root_entries(&d);
        let shorts: Vec<&[u8]> = e.iter().filter(|x| x[11] & 0x3F != 0x0F).map(|x| &x[..11]).collect();
        let mut uniq = shorts.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), shorts.len(), "apelidos repetidos: {shorts:?}");
        for (k, x) in e.iter().enumerate() {
            if x[11] & 0x3F == 0x0F && x[0] & 0x40 != 0 {
                // o grupo termina na proxima entrada que nao e VFAT
                let end = (k..e.len()).find(|&j| e[j][11] & 0x3F != 0x0F).unwrap();
                let sum = e[end][..11].iter().fold(0u8, |s, &b| s.rotate_right(1).wrapping_add(b));
                assert_eq!(x[13], sum, "checksum do grupo em {k}");
            }
        }
        assert_eq!(d.oob.get(), 0);
    }

    #[test]
    fn alias_collisions_get_tilde_numbers() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        fs.create_file(root, "foo", b"1").unwrap();
        fs.create_file(root, "FOO", b"2").unwrap();
        fs.create_file(root, "Foo", b"3").unwrap();
        assert_eq!(names(&mut fs), ["FOO", "Foo", "foo"]);
        assert_eq!(read(&mut fs, "/foo"), b"1");
        assert_eq!(read(&mut fs, "/FOO"), b"2");
        assert_eq!(read(&mut fs, "/Foo"), b"3");
    }

    #[test]
    fn remove_frees_long_entries_and_slots_are_reused() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        let name = "arquivo-com-nome-comprido-demais-para-8.3.txt";
        fs.create_file(root, name, b"x").unwrap();
        let used = root_entries(&d).len();
        let found = fs.find_entry(root, name).unwrap().unwrap();
        fs.remove(root, &found).unwrap();
        assert!(fs.lookup(&format!("/{name}")).is_err());
        assert!(names(&mut fs).is_empty());
        // Outro nome longo parecido em tamanho reaproveita as mesmas posicoes.
        fs.create_file(root, "outro-nome-comprido-demais-para-8.3-aqui.txt", b"y").unwrap();
        assert_eq!(root_entries(&d).len(), used, "nao reaproveitou as entradas apagadas");
    }

    #[test]
    fn rename_to_other_case_and_long_name() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        fs.create_file(root, "Foo", b"a").unwrap();
        let f = fs.find_entry(root, "Foo").unwrap().unwrap();
        fs.rename(root, &f, root, "foo").unwrap();
        assert_eq!(names(&mut fs), ["foo"]);
        let f = fs.find_entry(root, "foo").unwrap().unwrap();
        fs.rename(root, &f, root, "um-nome-novo-bem-comprido.dat").unwrap();
        assert_eq!(names(&mut fs), ["um-nome-novo-bem-comprido.dat"]);
        assert_eq!(read(&mut fs, "/um-nome-novo-bem-comprido.dat"), b"a");
        let f = fs.find_entry(root, "um-nome-novo-bem-comprido.dat").unwrap().unwrap();
        fs.rename(root, &f, root, "x").unwrap();
        assert_eq!(names(&mut fs), ["x"]);
    }

    #[test]
    fn directory_grows_with_many_long_names() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        for i in 0..60 {
            fs.create_file(root, &format!("arquivo-numero-{i:03}-com-nome-longo.dat"), &[i as u8; 10]).unwrap();
        }
        assert_eq!(names(&mut fs).len(), 60);
        for i in 0..60 {
            assert_eq!(read(&mut fs, &format!("/arquivo-numero-{i:03}-com-nome-longo.dat")), vec![i as u8; 10]);
        }
        // Subpasta com nome longo e arquivo dentro.
        fs.mkdir(root, "Pasta Com Espaco").unwrap();
        let sub = fs.lookup("/Pasta Com Espaco").unwrap();
        assert!(sub.is_dir);
        fs.create_file(sub.cluster, "dentro.txt", b"z").unwrap();
        assert_eq!(read(&mut fs, "/Pasta Com Espaco/dentro.txt"), b"z");
        assert_eq!(d.oob.get(), 0);
    }

    #[test]
    fn bad_vfat_checksum_falls_back_to_the_short_name() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        fs.create_file(root, "um-nome-longo-qualquer.txt", b"a").unwrap();
        // Estraga o checksum da primeira entrada VFAT.
        d.bytes.borrow_mut()[DATA + 13] ^= 0xFF;
        let n = names(&mut fs);
        assert_eq!(n.len(), 1);
        assert!(n[0].contains('~'), "deveria cair no apelido curto, veio {n:?}");
    }

    #[test]
    fn invalid_names_are_rejected() {
        let d = blank();
        let mut fs = Fat32::mount(d.clone()).unwrap();
        let root = fs.root();
        for bad in ["", ".", "..", "a/b", "a\\b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "fim.", "fim ", "tab\there"] {
            assert!(fs.create_file(root, bad, b"x").is_err(), "{bad:?} aceito");
        }
        let longo = "x".repeat(256);
        assert!(fs.create_file(root, &longo, b"x").is_err());
        assert!(fs.create_file(root, &"y".repeat(255), b"x").is_ok());
        assert_eq!(d.oob.get(), 0);
    }
}
