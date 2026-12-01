//! rdbench: mede a velocidade de LEITURA de um arquivo grande do `/dados` (exFAT) no cartão SD.
//!
//! Uso: `rdbench [arquivo]`. Sem argumento escolhe o MAIOR arquivo da raiz de `/dados` (copie um arquivo de
//! 16 MiB ou mais para a letra DADOS no Windows, ex.: um .zip qualquer; amps e IRs servem).
//!
//! Mede, com o contador do sistema (CNTPCT_EL0):
//! * leitura sequencial com pedidos de 4 KiB, 64 KiB e 1 MiB (`ulib::fs::Reader`, syscall `fs` op 10);
//! * leituras aleatórias de 4 KiB (tempo por leitura), que é o padrão de acesso de quem busca um trecho de
//!   um IR/modelo grande.
//!
//! Cada teste lê até 8 MiB, então leva alguns segundos. `q` ou Menu sai. Veja docs/STORE.md.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write;
use ulib::app::{self, App};
use ulib::fs::Reader;
use ulib::println;
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};

ulib::entry!(main);

/// Quanto cada teste lê, no máximo.
const POR_TESTE: u64 = 8 << 20;
const BUF: usize = 1 << 20;

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}
static BUFFER: Big<[u8; BUF]> = Big(UnsafeCell::new([0; BUF]));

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

struct Bench;

impl Bench {
    fn rodar(&self) {
        let mut path = Text::<96>::new();
        let arg = ulib::args().trim();
        let tam = if arg.is_empty() {
            match maior_arquivo(&mut path) {
                Some(t) => t,
                None => {
                    println!("rdbench: /dados esta vazio. Copie um arquivo grande (16 MiB ou mais) para a letra DADOS no Windows.");
                    return;
                }
            }
        } else {
            let _ = write!(path, "{arg}");
            match ulib::fs::stat64(arg) {
                Some((t, false)) => t,
                _ => {
                    println!("rdbench: {arg}: arquivo nao encontrado");
                    return;
                }
            }
        };
        println!("rdbench: {} ({} KiB)", path.as_str(), tam >> 10);
        if tam < 1 << 20 {
            println!("rdbench: arquivo pequeno demais (< 1 MiB) para medir; use um maior.");
            return;
        }
        let Some(mut r) = Reader::open(path.as_str()) else {
            println!("rdbench: nao abriu {}", path.as_str());
            return;
        };
        let buf = unsafe { &mut *BUFFER.0.get() };
        let total = tam.min(POR_TESTE);

        // Sequencial com pedidos de tamanhos diferentes.
        for &bloco in &[4 << 10, 64 << 10, 1 << 20] {
            r.seek(0);
            let mut lido = 0u64;
            let t0 = ticks();
            while lido < total {
                let n = (total - lido).min(bloco as u64) as usize;
                match r.read(&mut buf[..n]) {
                    Some(0) | None => break,
                    Some(k) => lido += k as u64,
                }
            }
            let tk = ticks() - t0;
            let (i, c) = mib_s(lido, tk);
            println!("  sequencial, pedidos de {:>4} KiB: {i}.{c:02} MiB/s  ({lido} bytes em {} ms)", bloco >> 10, ms(tk));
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
                println!("  aleatorio: falha lendo em {off}");
                return;
            }
            gasto += tk;
            pior = pior.max(tk);
            lidas += 1;
        }
        let us = |tk: u64| tk * 1_000_000 / tick_freq();
        println!("  aleatorio, {lidas} leituras de 4 KiB: media {} us, pior {} us", us(gasto / lidas), us(pior));
        println!("pronto. (q ou Menu sai)");
    }
}

impl App for Bench {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }
    fn on_start(&mut self) {
        print_clear();
        self.rodar();
    }
}

fn print_clear() {
    ulib::print!("\x0c");
}

fn main() {
    app::run(&mut Bench);
}
