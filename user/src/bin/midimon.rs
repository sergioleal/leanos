//! midimon: mostra ao vivo tudo que os controladores MIDI mandam
//! (teclas, knobs, faders, botões, pitch bend, clock).
//! D6: Pausar/Retomar | Limpar tela | Menu (tecla 15). Só quando o D6 não está ligado
//! a tecla q do teclado também volta ao menu.
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::state::{StateReader, StateWriter};
use ulib::{print, println, MidiEvent};

ulib::entry!(main);

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

const POS_PAUSE: usize = 0;
const POS_CLEAR: usize = 1;
const ICONS: [(usize, &[u8]); 2] = [
    (POS_PAUSE, ulib::icon!("midi_pause")),
    (POS_CLEAR, ulib::icon!("midi_clear")),
];

struct MidiMon {
    /// Nomes dos dispositivos (até 8, 24 letras cada) para mostrar nos eventos.
    names: [[u8; 24]; 8],
    lens: [usize; 8],
    /// Quantos dispositivos já foram mostrados.
    known: usize,
    paused: bool,
    events: [MidiEvent; 64],
    clock_ticks: u64,
    last_clock_report: u64,
    last_check: u64,
}

impl App for MidiMon {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn state_version(&self) -> u32 {
        1
    }
    fn save_state(&self, w: &mut StateWriter) {
        w.put_bool(self.paused);
    }
    fn load_state(&mut self, r: &mut StateReader) {
        let paused = r.get_bool();
        if !r.failed() {
            self.paused = paused;
        }
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn on_start(&mut self) {
        app::header("Monitor MIDI", "Mexa nos knobs, faders e teclas dos controladores.");
        println!(
            " D6: Pausar (tecla {}) congela a lista | Limpar (tecla {}) apaga a tela | Menu (tecla {}) volta.",
            app::key_label(POS_PAUSE),
            app::key_label(POS_CLEAR),
            app::key_label(app::MENU_POS)
        );
    }
    fn on_press(&mut self, pos: usize) {
        match pos {
            POS_PAUSE => {
                self.paused = !self.paused;
                println!("-- {} --", if self.paused { "pausado" } else { "retomado" });
            }
            POS_CLEAR => print!("\x0c"),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        // A cada segundo: controladores podem aparecer.
        if now.saturating_sub(self.last_check) >= 1000 || self.last_check == 0 {
            self.last_check = now.max(1);
            self.scan_devices();
        }
        let n = ulib::midi_read(&mut self.events);
        if self.paused {
            return n > 0; // lê (para não acumular) mas não mostra
        }
        self.show(n);
        // Clock MIDI (ex.: KeyStep tocando): mostra o andamento a cada 2 s.
        if now - self.last_clock_report >= 2000 {
            if self.clock_ticks > 0 {
                let bpm = self.clock_ticks * 60_000 / 24 / (now - self.last_clock_report);
                println!("[clock] {} pulsos em 2 s = ~{bpm} BPM", self.clock_ticks);
            }
            self.clock_ticks = 0;
            self.last_clock_report = now;
        }
        n > 0
    }
}

impl MidiMon {
    fn scan_devices(&mut self) {
        let mut lbuf = [0u8; 512];
        let list = ulib::midi_list(&mut lbuf);
        if list.lines().count() > self.known {
            for line in list.lines().skip(self.known) {
                println!("  [novo] dispositivo MIDI {line}");
                if let Some((n, name)) = line.split_once(": ") {
                    if let Ok(i) = n.parse::<usize>() {
                        if i < 8 {
                            let b = name.as_bytes();
                            let len = b.len().min(24);
                            self.names[i][..len].copy_from_slice(&b[..len]);
                            self.lens[i] = len;
                        }
                    }
                }
            }
            self.known = list.lines().count();
        }
    }

    fn show(&mut self, n: usize) {
        for i in 0..n {
            let e = self.events[i];
            if e.status == 0xF8 {
                self.clock_ticks += 1; // clock: 24 por semínima, não imprime um por um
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
                && self.events[i + 1..n]
                    .iter()
                    .any(|o| o.device == e.device && o.status == e.status && (is_bend || o.data1 == e.data1))
            {
                continue;
            }
            let d = e.device as usize;
            let name = if d < 8 { core::str::from_utf8(&self.names[d][..self.lens[d]]).unwrap_or("?") } else { "?" };
            print!("[{name}] ");
            describe(&e);
        }
    }
}

fn main() {
    app::run(&mut MidiMon {
        names: [[0; 24]; 8],
        lens: [0; 8],
        known: 0,
        paused: false,
        events: [MidiEvent { device: 0, status: 0, data1: 0, data2: 0 }; 64],
        clock_ticks: 0,
        last_clock_report: ulib::uptime_ms(),
        last_check: 0,
    });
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
