//! tela2: demonstracao do segundo monitor (syscalls display2_*).
#![no_std]
#![no_main]

use ulib::{display2_fill, display2_size, display2_text, println, sleep, uptime_ms};

fn main() {
    let Some((w, h)) = display2_size() else {
        println!("tela2: nao ha segundo monitor");
        return;
    };
    println!("tela2: segundo monitor {w}x{h}; desenhando 10 s");
    display2_fill(0, 0, w, h, 0x101828);
    display2_text(40, 40, 4, "LeanOS: tela 2 funcionando!", 0x7CD992, 0x101828);
    // Barras de cor e um quadrado que anda.
    let cores = [0xFF0000, 0x00FF00, 0x0000FF, 0xFFFF00, 0xFF00FF, 0x00FFFF, 0xFFFFFF];
    let bw = w / cores.len() as u32;
    for (i, c) in cores.iter().enumerate() {
        display2_fill(i as u32 * bw, h / 2, bw, h / 4, *c);
    }
    let t0 = uptime_ms();
    let mut x = 0u32;
    while uptime_ms() - t0 < 10_000 {
        display2_fill(x, 160, 60, 60, 0x101828);
        x = (x + 12) % (w - 60);
        display2_fill(x, 160, 60, 60, 0xFFA040);
        let mut buf = [0u8; 24];
        let secs = (uptime_ms() / 1000) as u32;
        let s = fmt_u32(&mut buf, secs);
        display2_text(40, 100, 3, s, 0xE0E0E0, 0x101828);
        sleep(30);
    }
}

fn fmt_u32(buf: &mut [u8; 24], mut n: u32) -> &str {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap()
}

ulib::entry!(main);
