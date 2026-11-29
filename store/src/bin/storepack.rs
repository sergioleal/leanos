//! Ferramenta do PC: monta/confere o pacote de dados do LeanOS e gera uma imagem da região crua.
//!
//! ```text
//! storepack pack   <pasta> <saida.pkg>
//! storepack info   <arquivo.pkg>
//! storepack verify <arquivo.pkg>
//! storepack import <pasta-de-dados-do-vstboard> <saida.pkg> [--setlist arq.setlist.toml] [--com-estado]
//! storepack region <saida.img> <arquivo.pkg> [pkg_mib=512] [log_metade_setores=32768]
//! ```
//! Esta ferramenta NUNCA grava em cartão; `region` só cria um arquivo de imagem. Gravar no cartão
//! é papel do scripts\sd-install.ps1 (a combinar).

use leanos_store::block::{BlockDev, SETOR};
use leanos_store::log::Log;
use leanos_store::pkg::{Package, build};
use leanos_store::region::Layout;
use leanos_store::vstboard;
use leanos_store::Error;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};

struct FileDev {
    f: fs::File,
    n: u64,
}
impl BlockDev for FileDev {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        self.f.seek(SeekFrom::Start(lba * SETOR as u64)).map_err(|_| Error::Io)?;
        self.f.read_exact(buf).map_err(|_| Error::Io)
    }
    fn write(&mut self, lba: u64, d: &[u8]) -> Result<(), Error> {
        self.f.seek(SeekFrom::Start(lba * SETOR as u64)).map_err(|_| Error::Io)?;
        self.f.write_all(d).map_err(|_| Error::Io)
    }
    fn sectors(&self) -> u64 {
        self.n
    }
}

fn uso() -> ! {
    eprintln!("uso: storepack pack <pasta> <saida.pkg> | info <pkg> | verify <pkg> | region <img> <pkg> [pkg_mib] [log_metade_setores]");
    std::process::exit(2)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        uso();
    }
    let r: Result<(), String> = (|| match a[1].as_str() {
        "pack" if a.len() == 4 => {
            let bytes = build::from_dir(std::path::Path::new(&a[2])).map_err(|e| e.to_string())?;
            fs::write(&a[3], &bytes).map_err(|e| e.to_string())?;
            let p = Package::parse(&bytes).map_err(|e| format!("{e:?}"))?;
            println!("{}: {} entradas, {} bytes", a[3], p.len(), bytes.len());
            Ok(())
        }
        "import" if a.len() >= 4 => {
            let mut op = vstboard::Opcoes::default();
            let mut k = 4;
            while k < a.len() {
                match a[k].as_str() {
                    "--setlist" if k + 1 < a.len() => {
                        op.setlist = Some(a[k + 1].clone().into());
                        k += 1;
                    }
                    "--com-estado" => op.guarda_estado = true,
                    _ => uso(),
                }
                k += 1;
            }
            let mut b = build::Builder::new();
            let r = vstboard::importa(std::path::Path::new(&a[2]), &op, &mut b)?;
            let bytes = b.build();
            fs::write(&a[3], &bytes).map_err(|e| e.to_string())?;
            println!("{}: {} boards, {} músicas, {} arquivos de mídia, {} soundfonts, {} bytes", a[3], r.boards, r.musicas, r.midia, r.soundfonts, bytes.len());
            for av in r.avisos {
                eprintln!("aviso: {av}");
            }
            Ok(())
        }
        "info" | "verify" if a.len() == 3 => {
            let bytes = fs::read(&a[2]).map_err(|e| e.to_string())?;
            let p = Package::parse(&bytes).map_err(|e| format!("{e:?}"))?;
            if a[1] == "info" {
                for e in p.iter() {
                    println!("{:>10}  tipo {}  {}", e.dados.len(), e.kind, e.nome);
                }
            }
            p.verify().map_err(|e| format!("{e:?}"))?;
            println!("ok: {} entradas, {} bytes, CRCs conferem", p.len(), p.total());
            Ok(())
        }
        "region" if a.len() >= 4 => {
            let bytes = fs::read(&a[3]).map_err(|e| e.to_string())?;
            Package::parse(&bytes).map_err(|e| format!("pacote inválido: {e:?}"))?;
            let mib: u64 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(512);
            let half: u64 = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(32768);
            let pkg_set = mib * 1024 * 1024 / SETOR as u64;
            let total = 1 + pkg_set + 2 * half;
            let f = fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&a[2]).map_err(|e| e.to_string())?;
            f.set_len(total * SETOR as u64).map_err(|e| e.to_string())?;
            let mut d = FileDev { f, n: total };
            let l = Layout::format(&mut d, 0, total, pkg_set, half).map_err(|e| format!("{e:?}"))?;
            l.grava_pacote(&mut d, &bytes).map_err(|e| format!("{e:?}"))?;
            Log::format(&mut d, l.log_lba, half).map_err(|e| format!("{e:?}"))?;
            println!("{}: {} setores ({} MiB)", a[2], total, total * SETOR as u64 / 1048576);
            Ok(())
        }
        _ => uso(),
    })();
    if let Err(e) = r {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}
