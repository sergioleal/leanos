//! midimon: mostra ao vivo tudo que os controladores MIDI mandam
//! (teclas, knobs, faders, botões, pitch bend, clock).
//! D6: Menu (volta ao menu inicial) | Pausar/Retomar | Limpar tela. Só quando o D6
//! não está ligado a tecla q serve de plano B para voltar ao menu.
#![no_std]
#![no_main]

use ulib::{print, println, MidiEvent};

ulib::entry!(main);

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

const ICON_MENU: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/home.jpg"));
const ICON_PAUSE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/midi_pause.jpg"));
const ICON_CLEAR: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/midi_clear.jpg"));
const POS_MENU: usize = 0;
const POS_PAUSE: usize = 1;
const POS_CLEAR: usize = 2;

fn send_icons() {
    ulib::deck_brightness(80);
    ulib::deck_clear();
    ulib::deck_image(POS_MENU, ICON_MENU);
    ulib::deck_image(POS_PAUSE, ICON_PAUSE);
    ulib::deck_image(POS_CLEAR, ICON_CLEAR);
    ulib::deck_commit();
}

fn main() {
    // Guarda os nomes (até 8 dispositivos, 24 letras cada) para mostrar nos eventos.
    let mut names = [[0u8; 24]; 8];
    let mut lens = [0usize; 8];
    let mut known = 0usize; // quantos dispositivos já foram mostrados
    println!("Monitor MIDI. Mexa nos knobs, faders e teclas dos controladores.");
    println!("D6: Menu volta ao menu | Pausar congela a lista | Limpar apaga a tela.");

    while ulib::deck_event().is_some() {} // descarta toques que sobraram do menu
    let mut deck_ready = false;
    let mut paused = false;
    let mut events = [MidiEvent { device: 0, status: 0, data1: 0, data2: 0 }; 64];
    let mut clock_ticks: u64 = 0;
    let mut last_clock_report = ulib::uptime_ms();
    let mut last_check = 0u64;
    loop {
        let now = ulib::uptime_ms();
        // A cada segundo: o D6 pode ser (des)ligado e controladores podem aparecer.
        if now.saturating_sub(last_check) >= 1000 || last_check == 0 {
            last_check = now.max(1);
            let present = ulib::deck_present();
            if present && !deck_ready {
                send_icons();
                deck_ready = true;
            } else if !present {
                deck_ready = false;
            }
            let mut lbuf = [0u8; 512];
            let list = ulib::midi_list(&mut lbuf);
            if list.lines().count() > known {
                for line in list.lines().skip(known) {
                    println!("  [novo] dispositivo MIDI {line}");
                    if let Some((n, name)) = line.split_once(": ") {
                        if let Ok(i) = n.parse::<usize>() {
                            if i < 8 {
                                let b = name.as_bytes();
                                let len = b.len().min(24);
                                names[i][..len].copy_from_slice(&b[..len]);
                                lens[i] = len;
                            }
                        }
                    }
                }
                known = list.lines().count();
            }
        }
        if let Some(c) = ulib::try_getchar() {
            if (c == b'q' || c == b'Q') && !ulib::deck_present() {
                return; // plano B sem D6
            }
        }
        if let Some((pos, true)) = ulib::deck_event() {
            match pos {
                POS_MENU => return,
                POS_PAUSE => {
                    paused = !paused;
                    println!("-- {} --", if paused { "pausado" } else { "retomado" });
                }
                POS_CLEAR => print!("\x0c"),
                _ => {}
            }
        }
        let n = ulib::midi_read(&mut events);
        if paused {
            continue_idle(n);
            continue; // lê (para não acumular) mas não mostra
        }
        for i in 0..n {
            let e = &events[i];
            if e.status == 0xF8 {
                clock_ticks += 1; // clock: 24 por semínima, não imprime um por um
                continue;
            }
            if e.status == 0xFE {
                continue; // "active sensing": só diz que o cabo está vivo
            }
            // Girar um knob manda dezenas de valores seguidos. Se há um valor MAIS
            // NOVO do mesmo controle (CC ou pitch bend) neste lote, mostra só ele.
            let is_cc = e.status & 0xF0 == 0xB0;
            let is_bend = e.status & 0xF0 == 0xE0;
            if (is_cc || is_bend)
                && events[i + 1..n]
                    .iter()
                    .any(|o| o.device == e.device && o.status == e.status && (is_bend || o.data1 == e.data1))
            {
                continue;
            }
            let d = e.device as usize;
            let name = if d < 8 { core::str::from_utf8(&names[d][..lens[d]]).unwrap_or("?") } else { "?" };
            print!("[{name}] ");
            describe(e);
        }
        // Clock MIDI (ex.: KeyStep tocando): mostra o andamento a cada 2 s.
        if now - last_clock_report >= 2000 {
            if clock_ticks > 0 {
                let bpm = clock_ticks * 60_000 / 24 / (now - last_clock_report);
                println!("[clock] {clock_ticks} pulsos em 2 s = ~{bpm} BPM");
            }
            clock_ticks = 0;
            last_clock_report = now;
        }
        if n == 0 {
            ulib::sleep(5);
        }
    }
}

/// Dorme um pouco quando não chegou nada.
fn continue_idle(n: usize) {
    if n == 0 {
        ulib::sleep(5);
    }
}

fn describe(e: &MidiEvent) {
    let ch = (e.status & 0x0F) + 1;
    match e.status & 0xF0 {
        0x90 if e.data2 > 0 => println!("nota ON  {:<4} vel {:>3}  canal {ch}", note(e.data1), e.data2),
        0x80 | 0x90 => println!("nota OFF {:<4}          canal {ch}", note(e.data1)),
        0xB0 => {
            // Controle (knob/fader/botão): barra proporcional ao valor (0-127).
            let filled = (e.data2 as usize * 16) / 127;
            let mut bar = [b'.'; 16];
            for c in bar.iter_mut().take(filled) {
                *c = b'#';
            }
            println!(
                "CC {:>3} = {:>3} [{}]  canal {ch}",
                e.data1,
                e.data2,
                core::str::from_utf8(&bar).unwrap_or("")
            );
        }
        0xE0 => {
            let v = ((e.data2 as i32) << 7 | e.data1 as i32) - 8192;
            println!("pitch bend {v:>6}  canal {ch}");
        }
        0xC0 => println!("program change {}  canal {ch}", e.data1),
        0xD0 => println!("aftertouch {}  canal {ch}", e.data1),
        0xA0 => println!("aftertouch {} = {}  canal {ch}", note(e.data1), e.data2),
        _ => match e.status {
            0xFA => println!("START"),
            0xFB => println!("CONTINUE"),
            0xFC => println!("STOP"),
            0xF0 => println!("SysEx {:02x} {:02x} ...", e.data1, e.data2),
            s => println!("mensagem {s:02x} {:02x} {:02x}", e.data1, e.data2),
        },
    }
}

/// Número da nota -> nome (60 = C4, o "dó central").
fn note(n: u8) -> NoteName {
    NoteName(n)
}

struct NoteName(u8);
impl core::fmt::Display for NoteName {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let octave = self.0 as i32 / 12 - 1;
        let s = alloc_free_format(NOTES[(self.0 % 12) as usize], octave);
        f.pad(s.as_str())
    }
}

/// Monta "C#4" sem heap.
fn alloc_free_format(name: &str, octave: i32) -> Small {
    let mut s = Small { b: [0; 6], n: 0 };
    for &c in name.as_bytes() {
        s.push(c);
    }
    if octave < 0 {
        s.push(b'-');
        s.push(b'0' + (-octave) as u8);
    } else {
        s.push(b'0' + octave as u8);
    }
    s
}

struct Small {
    b: [u8; 6],
    n: usize,
}
impl Small {
    fn push(&mut self, c: u8) {
        if self.n < 6 {
            self.b[self.n] = c;
            self.n += 1;
        }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("?")
    }
}
