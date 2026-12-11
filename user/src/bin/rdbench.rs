//! rdbench: mede a velocidade de LEITURA de um arquivo grande do `/dados` (exFAT) no cartão SD.
//!
//! Uso: `rdbench [arquivo | gerar [mb]] [saida]`
//! * sem argumento escolhe o MAIOR arquivo da raiz de `/dados` (precisa de um arquivo de 16 MiB ou mais ali);
//! * `gerar [mb]` GERA o próprio arquivo de teste (padrão 8 MiB, até 64) em `/dados/testes/dados/rdbench.bin` pelo
//!   `ulib::fs::Writer`, confere o conteúdo byte a byte, mede e APAGA no fim: não depende de nada no cartão (é o
//!   modo dos testes automáticos, docs/TESTES.md);
//! * `saida` (opcional): arquivo onde também grava as linhas do resultado (ex.: `/dados/testes/dados/rdbench.txt`).
//!
//! Mede, com o contador do sistema (CNTPCT_EL0): escrita (no modo `gerar`), leitura sequencial com pedidos de 4 KiB,
//! 64 KiB e 1 MiB (`ulib::fs::Reader`) e 64 leituras aleatórias de 4 KiB. Cada teste lê até 8 MiB. `q` ou Menu sai.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write;
use ulib::app::{self, App};
use ulib::fs::{Reader, Writer};
use ulib::println;
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};

ulib::entry!(main);

/// Quanto cada teste lê, no máximo.
const POR_TESTE: u64 = 8 << 20;
const BUF: usize = 1 << 20;
const ARQ_GERADO: &str = "/dados/testes/dados/rdbench.bin";

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}
static BUFFER: Big<[u8; BUF]> = Big(UnsafeCell::new([0; BUF]));

/// As linhas impressas, guardadas para o arquivo de saída.
struct Registro {
    b: [u8; 4096],
    n: usize,
}
impl Write for Registro {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}
static REGISTRO: Big<Registro> = Big(UnsafeCell::new(Registro { b: [0; 4096], n: 0 }));

/// println! que também guarda a linha para o arquivo de saída.
macro_rules! lin {
    ($($a:tt)*) => {{
        let r = unsafe { &mut *REGISTRO.0.get() };
        let _ = writeln!(r, $($a)*);
        ulib::logln!($($a)*);
    }};
}

/// MiB/s com duas casas, em inteiros: (parte inteira, centésimos).
fn mib_s(bytes: u64, tk: u64) -> (u64, u64) {
    if tk == 0 {
        return (0, 0);
    }
    let x100 = bytes as u128 * tick_freq() as u128 * 100 / tk as u128 / (1 << 20);
    ((x100 / 100) as u64, (x100 % 100) as u64)
}

fn ms(tk: u64) -> u64 {
    tk * 1000 / tick_freq()
}

/// Byte `off` do padrão do arquivo gerado.
fn pad(off: u64) -> u8 {
    (off as u8).wrapping_mul(13).wrapping_add((off >> 8) as u8 ^ 0xA5)
}

/// Escolhe o maior arquivo da raiz de /dados.
fn maior_arquivo(out: &mut Text<96>) -> Option<u64> {
    let mut lista = [0u8; 2048];
    let texto = ulib::fs::list("/dados", &mut lista)?;
    let mut melhor: Option<(u64, Text<96>)> = None;
    for linha in texto.lines() {
        let Some((nome, tam)) = linha.split_once('\t') else { continue };
        if nome.ends_with('/') || nome.len() > 80 {
            continue;
        }
        let tam: u64 = tam.trim().parse().unwrap_or(0);
        if melhor.as_ref().map_or(true, |(t, _)| tam > *t) {
            let mut p = Text::<96>::new();
            let _ = write!(p, "/dados/{nome}");
            melhor = Some((tam, p));
        }
    }
    let (tam, p) = melhor?;
    *out = p;
    Some(tam)
}

/// Gera o arquivo de teste de `mb` MiB com o padrão, em etapas. Devolve os ticks gastos.
fn gera(mb: u64) -> Result<u64, &'static str> {
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir("/dados/testes/dados");
    let _ = ulib::fs::remove(ARQ_GERADO); // sobra de uma execução interrompida
    let buf = unsafe { &mut *BUFFER.0.get() };
    let tam = mb << 20;
    let t0 = ticks();
    let mut w = Writer::begin(ARQ_GERADO, tam).ok_or("nao deu para criar o arquivo de teste (/dados montado?)")?;
    let mut off = 0u64;
    while off < tam {
        let n = (tam - off).min(BUF as u64) as usize;
        for (i, b) in buf[..n].iter_mut().enumerate() {
            *b = pad(off + i as u64);
        }
        if !w.write(&buf[..n]) {
            return Err("falha gravando o arquivo de teste");
        }
        off += n as u64;
    }
    if !w.finish() {
        return Err("finish do arquivo de teste falhou");
    }
    Ok(ticks() - t0)
}

/// `sair`: com arquivo de saída (uso em script) o app termina sozinho; sem ele, espera Menu/`q` como os outros apps.
struct Bench {
    sair: bool,
}

impl Bench {
    fn rodar(&mut self) {
        let mut path = Text::<96>::new();
        let mut it = ulib::args().split_whitespace();
        let primeiro = it.next();
        let mut saida = Text::<96>::new();
        let mut gerado = false;
        let mut conferir = false;
        let tam = match primeiro {
            Some("gerar") => {
                let mb: u64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(8).clamp(1, 64);
                if let Some(s) = it.next() {
                    saida = Text::from_str(s);
                }
                match gera(mb) {
                    Ok(tk) => {
                        let (i, c) = mib_s(mb << 20, tk);
                        lin!("rdbench: gerou {} MiB em {ARQ_GERADO}: escrita {i}.{c:02} MiB/s ({} ms)", mb, ms(tk));
                        gerado = true;
                        conferir = true;
                        path = Text::from_str(ARQ_GERADO);
                        mb << 20
                    }
                    Err(e) => {
                        lin!("rdbench: FALHA {e}");
                        return self.fim(&saida, gerado);
                    }
                }
            }
            outro => {
                if let Some(s) = it.next() {
                    saida = Text::from_str(s);
                }
                match outro {
                    None => match maior_arquivo(&mut path) {
                        Some(t) => t,
                        None => {
                            lin!("rdbench: /dados esta vazio. Use 'rdbench gerar' (gera o proprio arquivo) ou copie um arquivo de 16 MiB ou mais para a letra DADOS.");
                            return self.fim(&saida, gerado);
                        }
                    },
                    Some(arq) => {
                        path = Text::from_str(arq);
                        match ulib::fs::stat64(arq) {
                            Some((t, false)) => t,
                            _ => {
                                lin!("rdbench: {arq}: arquivo nao encontrado");
                                return self.fim(&saida, gerado);
                            }
                        }
                    }
                }
            }
        };
        lin!("rdbench: {} ({} KiB)", path.as_str(), tam >> 10);
        if tam < 1 << 20 {
            lin!("rdbench: arquivo pequeno demais (< 1 MiB) para medir; use um maior.");
            return self.fim(&saida, gerado);
        }
        let Some(mut r) = Reader::open(path.as_str()) else {
            lin!("rdbench: nao abriu {}", path.as_str());
            return self.fim(&saida, gerado);
        };
        let buf = unsafe { &mut *BUFFER.0.get() };
        let total = tam.min(POR_TESTE);

        // Sequencial com pedidos de tamanhos diferentes (no modo `gerar`, o de 1 MiB confere o conteúdo).
        let mut diferentes = 0u64;
        for &bloco in &[4 << 10, 64 << 10, 1 << 20] {
            r.seek(0);
            let mut lido = 0u64;
            let t0 = ticks();
            while lido < total {
                let n = (total - lido).min(bloco as u64) as usize;
                match r.read(&mut buf[..n]) {
                    Some(0) | None => break,
                    Some(k) => {
                        if conferir && bloco == 1 << 20 {
                            diferentes += buf[..k].iter().enumerate().filter(|&(i, &b)| b != pad(lido + i as u64)).count() as u64;
                        }
                        lido += k as u64;
                    }
                }
            }
            let tk = ticks() - t0;
            let (i, c) = mib_s(lido, tk);
            lin!("  sequencial, pedidos de {:>4} KiB: {i}.{c:02} MiB/s  ({lido} bytes em {} ms)", bloco >> 10, ms(tk));
            if lido < total {
                lin!("  FALHA: a leitura parou em {lido} de {total} bytes");
            }
        }
        if conferir {
            if diferentes == 0 {
                lin!("  conteudo conferido (padrao byte a byte): OK");
            } else {
                lin!("  FALHA: {diferentes} bytes diferentes do padrao gravado");
            }
        }

        // Aleatório: 64 leituras de 4 KiB em posições espalhadas pelo arquivo.
        let mut x = 0x2545_F491u64;
        let (mut gasto, mut lidas, mut pior) = (0u64, 0u64, 0u64);
        for _ in 0..64 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let off = (x % (tam - 4096)) & !511;
            let t0 = ticks();
            let n = r.read_exact_at(off, &mut buf[..4096]);
            let tk = ticks() - t0;
            if !n {
                lin!("  aleatorio: FALHA lendo em {off}");
                return self.fim(&saida, gerado);
            }
            gasto += tk;
            pior = pior.max(tk);
            lidas += 1;
        }
        let us = |tk: u64| tk * 1_000_000 / tick_freq();
        lin!("  aleatorio, {lidas} leituras de 4 KiB: media {} us, pior {} us", us(gasto / lidas), us(pior));
        self.fim(&saida, gerado);
    }

    /// Apaga o arquivo gerado, grava a saída (se pedida) e imprime a última linha.
    fn fim(&mut self, saida: &Text<96>, gerado: bool) {
        self.sair = !saida.is_empty();
        if gerado {
            let ok = ulib::fs::remove(ARQ_GERADO);
            lin!("rdbench: arquivo de teste {}", if ok { "apagado" } else { "NAO foi apagado" });
        }
        let r = unsafe { &*REGISTRO.0.get() };
        if !saida.is_empty() {
            let ok = ulib::fs::write(saida.as_str(), &r.b[..r.n]);
            println!("rdbench: {} {}", if ok { "resultado gravado em" } else { "FALHA ao gravar" }, saida.as_str());
        }
        if !self.sair {
            println!("pronto. (q ou Menu sai)");
        }
    }
}

impl App for Bench {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }
    fn on_start(&mut self) {
        ulib::print!("\x0c");
        self.rodar();
    }
    fn wants_exit(&self) -> bool {
        self.sair
    }
}

fn main() {
    app::run(&mut Bench { sair: false });
}
