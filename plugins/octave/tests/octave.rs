//! Testes do plugin octave pela ABI (PC): cargo test --release --target x86_64-pc-windows-msvc
//!
//! A REFERENCIA e uma copia fiel do algoritmo de `octave.rs` do PluginBoard (crates/engine/src/octave.rs), com duas linhas
//! de atraso (dois canais) e sem os tipos do engine, parametrizada pelas funcoes numericas (`Mat`):
//! - `MatPlugin`: as funcoes do proprio plugin (`plg_octave::mat`). A saida do plugin tem de ser IDENTICA bit a bit
//!   (prova que o porte mono, a tabela do crossfade e o bloco de qualquer tamanho nao mudaram a logica);
//! - `MatStd`: `powf`/`cos`/`sin`/`sqrt` da `std`, como no original. A saida do plugin tem de ficar a ~1e-4 dela (as funcoes
//!   transcendentes diferem na ultima casa e o erro nao cresce).
use lops::host::{Instance, Module};
use lops::{HostApi, ABI_VERSION};
use plg_octave::{mat, OctavePlugin};
use std::f32::consts::{FRAC_PI_2, PI};

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_free(p: *mut u8, size: usize, align: usize) {
    unsafe { std::alloc::dealloc(p, std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_log(_m: *const u8, _l: usize) {}
unsafe extern "C" fn h_up() -> u64 {
    0
}
static HOST: HostApi = HostApi { abi: ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_up };
static TABLE: lops::PluginTable = lops::table::<OctavePlugin>();

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

fn instancia(shift: f32, dry: f32, wet: f32, bloco: u32) -> Instance {
    let mut p = modulo().instance(&HOST, 48000.0, bloco).unwrap();
    p.set_param(0, shift).unwrap();
    p.set_param(1, dry).unwrap();
    p.set_param(2, wet).unwrap();
    p
}

fn roda(p: &mut Instance, x: &[f32], bloco: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(x.len());
    for blk in x.chunks(bloco) {
        let mut y = vec![0.0f32; blk.len()];
        p.process(blk, &mut y).unwrap();
        out.extend(y);
    }
    out
}

/// Sinal de teste: acorde com envelope (ataques) mais um pouco de ruido, para o SOLA ter o que decidir.
fn sinal(n: usize) -> Vec<f32> {
    let mut s: u32 = 777;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let ruido = ((s >> 8) as f32 / 8388608.0 - 1.0) * 0.01;
            let t = i as f32 / 48000.0;
            let env = 0.6 + 0.4 * (t * 3.0).sin();
            env * (0.4 * (2.0 * PI * 220.0 * t).sin() + 0.2 * (2.0 * PI * 330.0 * t).sin() + 0.1 * (2.0 * PI * 1250.0 * t).sin()) + ruido
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// Referencia: copia do octave.rs do PluginBoard
// ---------------------------------------------------------------------------------------

trait Mat {
    fn ratio(st: f32) -> f32;
    fn db(db: f32) -> f32;
    fn fade(t: f32) -> (f32, f32);
    fn sqrt(x: f32) -> f32;
}
struct MatPlugin;
impl Mat for MatPlugin {
    fn ratio(st: f32) -> f32 {
        mat::ratio(st)
    }
    fn db(db: f32) -> f32 {
        mat::db_to_linear(db)
    }
    fn fade(t: f32) -> (f32, f32) {
        mat::fade_gains(t)
    }
    fn sqrt(x: f32) -> f32 {
        mat::sqrt(x)
    }
}
struct MatStd;
impl Mat for MatStd {
    fn ratio(st: f32) -> f32 {
        2f32.powf(st.clamp(-36.0, 36.0) / 12.0)
    }
    fn db(db: f32) -> f32 {
        if db <= -60.0 { 0.0 } else { 10f32.powf(db.clamp(-60.0, 12.0) / 20.0) }
    }
    fn fade(t: f32) -> (f32, f32) {
        ((t * FRAC_PI_2).cos().powi(2), (t * FRAC_PI_2).sin().powi(2))
    }
    fn sqrt(x: f32) -> f32 {
        x.sqrt()
    }
}

const WINDOW_MS: f32 = 40.0;
const SEARCH_MS: f32 = 8.0;
const MATCH_MS: f32 = 5.0;
const FADE_MS: f32 = 10.0;
const MIN_DELAY: f32 = 2.0;
const MAX_RATE: f32 = 192_000.0;

struct Ref<M: Mat> {
    ratio: f32,
    dry: f32,
    wet: f32,
    line: [Vec<f32>; 2],
    pos: usize,
    delay: [f32; 2],
    active: usize,
    fade: Option<f32>,
    _m: std::marker::PhantomData<M>,
}

impl<M: Mat> Ref<M> {
    fn new(shift: f32, dry_db: f32, wet_db: f32) -> Self {
        let ms = WINDOW_MS + 2.0 * SEARCH_MS + MATCH_MS + 8.0 * FADE_MS;
        let len = (MAX_RATE * ms / 1000.0) as usize + 8;
        Ref { ratio: M::ratio(shift), dry: M::db(dry_db), wet: M::db(wet_db), line: [vec![0.0; len], vec![0.0; len]], pos: 0, delay: [MIN_DELAY; 2], active: 0, fade: None, _m: std::marker::PhantomData }
    }
    fn tap(&self, c: usize, d: f32) -> f32 {
        let len = self.line[c].len();
        let read = self.pos as f32 + len as f32 - d;
        let i0 = read.floor() as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = read - read.floor();
        self.line[c][i0] * (1.0 - frac) + self.line[c][i1] * frac
    }
    fn mono(&self, d: usize) -> f32 {
        let len = self.line[0].len();
        let i = (self.pos + len - d % len) % len;
        self.line[0][i] + self.line[1][i]
    }
    fn best_match(&self, from: f32, target: f32, search: usize, n: usize, lo: usize, hi: usize) -> f32 {
        let base = from.round() as usize;
        let score = |d: usize| {
            let (mut xy, mut yy) = (0.0f32, 1e-9f32);
            for j in (0..n).step_by(2) {
                let y = self.mono(d + j);
                xy += self.mono(base + j) * y;
                yy += y * y;
            }
            xy / M::sqrt(yy)
        };
        let t = target.round() as usize;
        let first = t.saturating_sub(search).max(lo);
        let last = (t + search).min(hi);
        if first > last {
            return target.clamp(lo as f32, hi as f32);
        }
        let mut best = (first, f32::MIN);
        for d in (first..=last).step_by(2) {
            let s = score(d);
            if s > best.1 {
                best = (d, s);
            }
        }
        for d in [best.0.saturating_sub(1), best.0 + 1] {
            if (first..=last).contains(&d) {
                let s = score(d);
                if s > best.1 {
                    best = (d, s);
                }
            }
        }
        best.0 as f32 + (from - base as f32)
    }
    /// Mesmo sinal nos dois canais de entrada; devolve o canal 0.
    fn process(&mut self, input: &[f32]) -> Vec<f32> {
        let sr = 48000.0f32;
        let ms = |v: f32| v * sr.min(MAX_RATE) / 1000.0;
        let (window, search, n) = (ms(WINDOW_MS), ms(SEARCH_MS) as usize, ms(MATCH_MS) as usize);
        let fade_len = ms(FADE_MS).max(1.0);
        let drift = 1.0 - self.ratio;
        let travel = drift.abs() * fade_len + 1.0;
        let lo = MIN_DELAY;
        let hi = lo + window + 2.0 * search as f32 + travel;
        let max_d = (self.line[0].len() - n - 4) as f32;
        let mut out = vec![0.0f32; input.len()];
        for f in 0..input.len() {
            for c in 0..2 {
                self.line[c][self.pos] = input[f];
            }
            for d in &mut self.delay {
                *d = (*d + drift).clamp(lo, max_d);
            }
            let a = self.active;
            if self.fade.is_none() {
                let jump = if drift < 0.0 && self.delay[a] <= lo + travel {
                    Some(self.delay[a] + window)
                } else if drift > 0.0 && self.delay[a] >= hi - travel {
                    Some(self.delay[a] - window)
                } else {
                    None
                };
                if let Some(target) = jump {
                    let first = lo as usize + search;
                    let last = (max_d as usize).min(hi as usize + search);
                    self.delay[1 - a] = self.best_match(self.delay[a], target, search, n, first, last);
                    self.fade = Some(0.0);
                }
            }
            let (g_old, g_new) = match self.fade {
                Some(t) => M::fade(t),
                None => (1.0, 0.0),
            };
            for c in 0..2 {
                let x = self.line[c][self.pos];
                let mut wet = self.tap(c, self.delay[a]) * g_old;
                if g_new > 0.0 {
                    wet += self.tap(c, self.delay[1 - a]) * g_new;
                }
                if c == 0 {
                    out[f] = x * self.dry + wet * self.wet;
                }
            }
            if let Some(t) = self.fade {
                let t = t + 1.0 / fade_len;
                if t >= 1.0 {
                    self.active = 1 - a;
                    self.fade = None;
                } else {
                    self.fade = Some(t);
                }
            }
            self.pos = (self.pos + 1) % self.line[0].len();
        }
        out
    }
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

const CASOS: [(f32, f32, f32); 7] = [(-12.0, 0.0, 0.0), (12.0, 0.0, 0.0), (7.0, -6.0, -3.0), (-5.0, -60.0, 0.0), (19.0, 0.0, -60.0), (0.0, 0.0, 0.0), (-24.0, -3.0, 6.0)];

// ---------------------------------------------------------------------------------------

#[test]
fn descritor() {
    let m = modulo();
    assert_eq!(m.desc.id, "com.leanos.octave");
    let esperado = [("shift", -36.0, 36.0, -12.0), ("dry", -60.0, 12.0, 0.0), ("wet", -60.0, 12.0, 0.0)];
    assert_eq!(m.desc.params.len(), 3);
    for (d, e) in m.desc.params.iter().zip(esperado) {
        assert_eq!((d.name.as_str(), d.min, d.max, d.default), e);
    }
    assert_eq!((m.desc.block, m.desc.latency), (0, 0));
}

#[test]
fn identico_bit_a_bit_a_referencia_com_as_mesmas_funcoes() {
    let x = sinal(2 * 48000);
    for (st, dry, wet) in CASOS {
        let mut p = instancia(st, dry, wet, 64);
        let y = roda(&mut p, &x, 64);
        let r = Ref::<MatPlugin>::new(st, dry, wet).process(&x);
        assert_eq!(bits(&y), bits(&r), "shift {st} dry {dry} wet {wet}");
    }
}

#[test]
fn qualquer_tamanho_de_bloco_da_a_mesma_saida() {
    let x = sinal(48000);
    let mut base = None;
    for bloco in [1usize, 16, 32, 48, 64, 100, 128, 256] {
        let mut p = instancia(-12.0, 0.0, 0.0, bloco as u32);
        let y = bits(&roda(&mut p, &x, bloco));
        match &base {
            None => base = Some(y),
            Some(b) => assert_eq!(&y, b, "bloco {bloco}"),
        }
    }
}

#[test]
fn proximo_da_referencia_com_a_std() {
    let x = sinal(2 * 48000);
    for (st, dry, wet) in CASOS {
        let mut p = instancia(st, dry, wet, 64);
        let y = roda(&mut p, &x, 64);
        let r = Ref::<MatStd>::new(st, dry, wet).process(&x);
        let m = y.iter().zip(&r).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(m < 1e-3, "shift {st}: diferenca maxima {m} contra a referencia com a std");
    }
}

fn hz(x: &[f32]) -> f32 {
    x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32
}

#[test]
fn transpoe_pelos_intervalos_certos() {
    let x: Vec<f32> = (0..2 * 48000).map(|i| (2.0 * PI * 220.0 * i as f32 / 48000.0).sin() * 0.5).collect();
    for (st, quer) in [(12.0, 440.0), (-12.0, 110.0), (7.0, 329.63), (4.0, 277.18), (-5.0, 164.81), (19.0, 659.26)] {
        let mut p = instancia(st, -60.0, 0.0, 64);
        let y = roda(&mut p, &x, 64);
        let got = hz(&y[48000..]);
        assert!((got / quer - 1.0).abs() < 0.01, "{st:+} st: {got} Hz, esperado {quer}");
    }
}

#[test]
fn silencio_gera_silencio_e_sem_nan() {
    let mut p = instancia(-12.0, 0.0, 0.0, 64);
    let y = roda(&mut p, &vec![0.0; 6400], 64);
    assert!(y.iter().all(|&v| v == 0.0));
    let x: Vec<f32> = (0..6400).map(|i| if i % 2 == 0 { 1.0e3 } else { -1.0e3 }).collect();
    for st in [-36.0, -12.0, 0.0, 12.0, 36.0] {
        let mut p = instancia(st, 0.0, 0.0, 64);
        assert!(roda(&mut p, &x, 64).iter().all(|v| v.is_finite()), "shift {st}");
    }
}

#[test]
fn parametros_nos_limites() {
    let m = modulo();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x = sinal(9600);
    for (i, d) in m.desc.params.iter().enumerate() {
        for v in [d.min, d.default, d.max] {
            p.set_param(i as u32, v).unwrap();
            assert!(roda(&mut p, &x, 64).iter().all(|v| v.is_finite()), "{} = {v}", d.name);
        }
    }
}

#[test]
fn reset_repetivel() {
    let mut p = instancia(7.0, 0.0, 0.0, 64);
    let x = sinal(24000);
    p.reset();
    let a = roda(&mut p, &x, 64);
    p.reset();
    let b = roda(&mut p, &x, 64);
    assert_eq!(bits(&a), bits(&b));
}

#[test]
fn mudar_dry_ao_vivo_nao_da_salto() {
    // Seno de amplitude 0,5 so no dry; ao baixar o dry de 0 a -60 dB no meio, o maior degrau entre amostras seguidas
    // nao passa do de um seno de 220 Hz (~0,014) com folga: sem a rampa o corte seria de ate 0,5 de uma vez.
    let x: Vec<f32> = (0..48000).map(|i| (2.0 * PI * 220.0 * i as f32 / 48000.0).sin() * 0.5).collect();
    let mut p = instancia(0.0, 0.0, -60.0, 64);
    let mut y = roda(&mut p, &x[..24000], 64);
    p.set_param(1, -60.0).unwrap();
    y.extend(roda(&mut p, &x[24000..], 64));
    let degrau = y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    assert!(degrau < 0.03, "degrau maximo {degrau}");
    assert!(y[40000..].iter().all(|v| v.abs() < 1e-3), "o dry nao chegou a mudo");
}
