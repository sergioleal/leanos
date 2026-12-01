//! Ferramenta do PC: monta/confere o pacote de dados do LeanOS e gera uma imagem da região crua.
//!
//! ```text
//! storepack pack   <pasta> <saida.pkg>
//! storepack info   <arquivo.pkg>
//! storepack verify <arquivo.pkg>
//! storepack import <pasta-de-dados-do-vstboard> <saida.pkg> [--setlist arq.setlist.toml] [--com-estado]
//! storepack write  <alvo> <setores> <arquivo.pkg> [--base-setor N] [--formata] [--meia N] [--dry]
//! storepack mkexfat <img> <setor-inicial> <setores> [spc_shift=3] [rotulo=DADOS]   (imagem de TESTE/QEMU)
//! storepack exfat  <img> <setor-inicial> <setores> ls|cat|uso [/caminho]            (le uma particao exFAT)
//! storepack region <saida.img> <arquivo.pkg> [pkg_mib=512] [log_metade_setores=32768]
//! ```
//! `write` grava a região em `<alvo>` (arquivo de imagem ou \.\PhysicalDriveN), a partir do setor
//! `--base-setor`, em `<setores>` setores. Quem chama com um cartão real é o scripts\sd-store.ps1
//! (confere disco/partição, pede o OK do usuário). Sem `--formata`, uma região que já existe só tem o
//! PACOTE regravado (o log, com os presets do usuário, é preservado).

use leanos_store::block::{BlockDev, SETOR};
use leanos_store::log::Log;
use leanos_store::exfat::{ExFat, formatar};
use leanos_store::pkg::{Package, build};
use leanos_store::region::Layout;
use leanos_store::vstboard;
use leanos_store::Error;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};

struct FileDev {
    f: fs::File,
    n: u64,
    /// Deslocamento em setores (início da partição dentro do disco).
    base: u64,
}
impl BlockDev for FileDev {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        if lba >= self.n {
            return Err(Error::Io);
        }
        self.f.seek(SeekFrom::Start((self.base + lba) * SETOR as u64)).map_err(|_| Error::Io)?;
        self.f.read_exact(buf).map_err(|_| Error::Io)
    }
    fn write(&mut self, lba: u64, d: &[u8]) -> Result<(), Error> {
        if lba + (d.len() / SETOR) as u64 > self.n {
            return Err(Error::Io);
        }
        self.f.seek(SeekFrom::Start((self.base + lba) * SETOR as u64)).map_err(|_| Error::Io)?;
        self.f.write_all(d).map_err(|_| Error::Io)
    }
    fn flush(&mut self) -> Result<(), Error> {
        self.f.flush().map_err(|_| Error::Io)?;
        self.f.sync_all().map_err(|_| Error::Io)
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
        "write" if a.len() >= 5 => {
            let setores: u64 = a[3].parse().map_err(|_| "setores invalido".to_string())?;
            let bytes = fs::read(&a[4]).map_err(|e| e.to_string())?;
            Package::parse(&bytes).map_err(|e| format!("pacote invalido: {e:?}"))?;
            let (mut base, mut formata, mut meia, mut dry) = (0u64, false, 32768u64, false);
            let mut k = 5;
            while k < a.len() {
                match a[k].as_str() {
                    "--formata" => formata = true,
                    "--dry" => dry = true,
                    "--base-setor" if k + 1 < a.len() => {
                        base = a[k + 1].parse().map_err(|_| "base invalida".to_string())?;
                        k += 1;
                    }
                    "--meia" if k + 1 < a.len() => {
                        meia = a[k + 1].parse().map_err(|_| "meia invalida".to_string())?;
                        k += 1;
                    }
                    _ => uso(),
                }
                k += 1;
            }
            let f = fs::OpenOptions::new().read(true).write(!dry).open(&a[2]).map_err(|e| format!("{}: {e}", a[2]))?;
            let mut d = FileDev { f, n: setores, base };
            // Superbloco existente e do mesmo tamanho: só o pacote é regravado (o log fica).
            let l = match Layout::read(&mut d, 0) {
                Ok(l) if !formata => {
                    if l.regiao_setores != setores {
                        return Err(format!("a regiao existente tem {} setores e a particao {setores}; use --formata (APAGA o log)", l.regiao_setores));
                    }
                    println!("regiao existente: so o pacote sera regravado (log preservado)");
                    l
                }
                _ => {
                    let pkg_set = setores.checked_sub(1 + 2 * meia).ok_or("particao pequena demais para o log")?;
                    println!("regiao nova: superbloco + pacote + log vazio ({} MiB de pacote, log 2x{} KiB)", pkg_set / 2048, meia / 2);
                    if dry {
                        Layout::format_plan(0, setores, pkg_set, meia).map_err(|e| format!("{e:?}"))?
                    } else {
                        let l = Layout::format(&mut d, 0, setores, pkg_set, meia).map_err(|e| format!("{e:?}"))?;
                        Log::format(&mut d, l.log_lba, meia).map_err(|e| format!("{e:?}"))?;
                        l
                    }
                }
            };
            if (bytes.len() as u64).div_ceil(SETOR as u64) > l.pkg_setores {
                return Err(format!("pacote de {} bytes nao cabe na area ({} setores)", bytes.len(), l.pkg_setores));
            }
            if dry {
                println!("[dry-run] gravaria {} bytes do pacote; nada foi escrito.", bytes.len());
                return Ok(());
            }
            l.grava_pacote(&mut d, &bytes).map_err(|e| format!("{e:?}"))?;
            // Confere lendo de volta.
            let lido = l.carrega_pacote(&mut d).map_err(|e| format!("releitura: {e:?}"))?;
            if lido != bytes {
                return Err("releitura difere do pacote gravado".into());
            }
            Package::parse(&lido).map_err(|e| format!("{e:?}"))?.verify().map_err(|e| format!("{e:?}"))?;
            Log::open(&mut d, l.log_lba, l.log_half).map_err(|e| format!("log nao abre: {e:?}"))?;
            println!("ok: pacote de {} bytes gravado e conferido; log abre.", bytes.len());
            Ok(())
        }
        "mkexfat" if a.len() >= 5 => {
            // Formata uma particao exFAT MINIMA dentro de uma imagem (QEMU) e a registra na tabela MBR.
            let (ini, n): (u64, u64) = (a[3].parse().map_err(|_| "inicio invalido")?, a[4].parse().map_err(|_| "tamanho invalido")?);
            let spc: u32 = a.get(5).and_then(|x| x.parse().ok()).unwrap_or(3);
            let rotulo = a.get(6).map(|x| x.as_str()).unwrap_or("DADOS");
            let f = fs::OpenOptions::new().read(true).write(true).open(&a[2]).map_err(|e| format!("{}: {e}", a[2]))?;
            let total = ini + n;
            if f.metadata().map_err(|e| e.to_string())?.len() < total * SETOR as u64 {
                f.set_len(total * SETOR as u64).map_err(|e| e.to_string())?;
            }
            let mut d = FileDev { f, n: total, base: 0 };
            formatar(&mut d, ini, n, spc, rotulo).map_err(|e| format!("{e:?}"))?;
            let mut mbr = [0u8; SETOR];
            d.read(0, &mut mbr).map_err(|e| format!("{e:?}"))?;
            let slot = (0..4).find(|i| mbr[446 + i * 16 + 4] == 0).ok_or("MBR sem entrada livre")?;
            let e = 446 + slot * 16;
            mbr[e + 4] = 0x07;
            mbr[e + 8..e + 12].copy_from_slice(&(ini as u32).to_le_bytes());
            mbr[e + 12..e + 16].copy_from_slice(&(n as u32).to_le_bytes());
            mbr[510] = 0x55;
            mbr[511] = 0xAA;
            d.write(0, &mbr).map_err(|e| format!("{e:?}"))?;
            println!("{}: particao {} exFAT {:?} em {ini} ({} MiB)", a[2], slot + 1, rotulo, n / 2048);
            Ok(())
        }
        "exfat" if a.len() >= 6 => {
            let (ini, n): (u64, u64) = (a[3].parse().map_err(|_| "inicio invalido")?, a[4].parse().map_err(|_| "tamanho invalido")?);
            let f = fs::OpenOptions::new().read(true).open(&a[2]).map_err(|e| format!("{}: {e}", a[2]))?;
            let d = FileDev { f, n: ini + n, base: 0 };
            let mut v = ExFat::mount(d, ini).map_err(|e| format!("nao monta como exFAT: {e:?}"))?;
            let caminho = a.get(6).map(|x| x.as_str()).unwrap_or("");
            match a[5].as_str() {
                "ls" => {
                    for e in v.listar(caminho).map_err(|e| format!("{e:?}"))? {
                        println!("{:>10}  {}{}", e.tam, e.nome, if e.dir { "/" } else { "" });
                    }
                }
                "cat" => {
                    let e = v.buscar(caminho).map_err(|e| format!("{e:?}"))?.ok_or("nao encontrado")?;
                    let dados = v.ler_arquivo(&e).map_err(|e| format!("{e:?}"))?;
                    std::io::stdout().write_all(&dados).map_err(|e| e.to_string())?;
                }
                "uso" => {
                    let (livres, total) = v.uso().map_err(|e| format!("{e:?}"))?;
                    println!("{livres} clusters livres de {total} ({} KiB cada), rotulo {:?}", v.bytes_por_cluster() / 1024, v.label());
                }
                _ => uso(),
            }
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
            let mut d = FileDev { f, n: total, base: 0 };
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
