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
