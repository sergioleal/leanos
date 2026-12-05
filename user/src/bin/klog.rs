//! `klog ARQUIVO`: grava o log do kernel INTEIRO (o anel do `dmesg`, 64 KiB) num arquivo, sem passar pela tela.
//! Tela minima (regra do usuario 2026-12-05 15:05): descritores USB, audio-diag e eventos normais de porta vao so para o log;
//! o executor dos testes chama `klog` ao fim de cada roteiro (dmesg.txt) e o autorun no boot (dmesg_boot.txt).
#![no_std]
#![no_main]

use ulib::println;

ulib::entry!(main);

static mut BUF: [u8; 80 * 1024] = [0; 80 * 1024];

fn main() {
    let path = ulib::args().trim();
    if path.is_empty() {
        println!("uso: klog ARQUIVO  (grava o log do kernel inteiro; arquivo novo, substitui o anterior)");
        return;
    }
    let buf = unsafe { &mut *(&raw mut BUF) };
    // linhas = muitas: o kernel devolve o anel inteiro (limitado pelo tamanho do anel e do buffer)
    let t = ulib::dmesg(buf, 100_000).as_bytes();
    let _ = ulib::fs::remove(path);
    let ok = if t.len() <= 60 * 1024 {
        ulib::fs::write(path, t)
    } else {
        match ulib::fs::Writer::begin(path, t.len() as u64) {
            Some(mut w) => w.write(t) && w.finish(),
            None => false,
        }
    };
    if !ok {
        println!("ERRO klog: nao gravei {path} ({} bytes)", t.len());
    }
}
