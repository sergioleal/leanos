//! Toca uma senoide pela saida de audio USB (Quantum ES 2): `audiotest [segundos] [freq_hz]`.
//! (A mesma funcao esta no shell: `audio [segundos] [freq_hz]`.)
#![no_std]
#![no_main]

ulib::entry!(main);

fn main() {
    let (mut secs, mut freq) = (5u64, 440u64);
    for (i, tok) in ulib::args().split(' ').filter(|t| !t.is_empty()).enumerate() {
        if let Ok(v) = tok.parse::<u64>() {
            if i == 0 {
                secs = v;
            } else {
                freq = v;
            }
        }
    }
    ulib::audio::tone(secs, freq);
}
