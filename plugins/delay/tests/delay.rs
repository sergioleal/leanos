//! Testes do plugin delay pela ABI (PC): cargo test --release --target x86_64-pc-windows-msvc
//!
//! A REFERENCIA e uma copia fiel do algoritmo de `delay.rs` do PluginBoard (crates/engine/src/delay.rs): gerador,
//! `Humanizer`, `CopyFilter`, `Coefs` e a linha de atraso, com duas linhas (dois canais) alimentadas com o mesmo sinal e sem
//! `spread`; parametrizada pelas funcoes numericas (`Mat`):
//! - `MatPlugin`: as funcoes do plugin (`plg_delay::mat`). A saida do plugin tem de ser IDENTICA bit a bit (prova que o porte
//!   mono e o bloco de qualquer tamanho nao mudaram a logica);
//! - `MatStd`: `exp`/`powf` da `std`, como no original. A saida do plugin tem de ficar a ~1e-3 dela.
use lops::host::{Instance, Module};
use lops::{HostApi, ABI_VERSION};
use plg_delay::{mat, DelayPlugin, SEED};
use std::f32::consts::TAU;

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
static TABLE: lops::PluginTable = lops::table::<DelayPlugin>();

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

/// Parametros na ordem do descritor: min max level detune dynamics tone.
type P = [f32; 6];

fn instancia(p: P, bloco: u32) -> Instance {
    let mut i = modulo().instance(&HOST, 48000.0, bloco).unwrap();
    for (k, v) in p.iter().enumerate() {
        i.set_param(k as u32, *v).unwrap();
    }
    i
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

fn ruido(n: usize, seed: u32, amp: f32) -> Vec<f32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            ((s >> 8) as f32 / 8388608.0 - 1.0) * amp
        })
        .collect()
}

/// Sinal de teste: acorde com envelope mais um pouco de ruido.
fn sinal(n: usize) -> Vec<f32> {
    let r = ruido(n, 777, 0.01);
    (0..n)
        .map(|i| {
            let t = i as f32 / 48000.0;
            let env = 0.6 + 0.4 * (t * 3.0).sin();
            env * (0.4 * (TAU * 220.0 * t).sin() + 0.2 * (TAU * 330.0 * t).sin() + 0.1 * (TAU * 1250.0 * t).sin()) + r[i]
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// Referencia: copia do delay.rs do PluginBoard
// ---------------------------------------------------------------------------------------

trait Mat {
    fn exp(x: f32) -> f32;
    fn pow10(x: f32) -> f32;
    fn db(db: f32) -> f32;
}
struct MatPlugin;
impl Mat for MatPlugin {
    fn exp(x: f32) -> f32 {
        mat::exp(x)
    }
    fn pow10(x: f32) -> f32 {
        mat::pow10(x)
    }
    fn db(db: f32) -> f32 {
        mat::db_to_linear(db)
    }
}
struct MatStd;
impl Mat for MatStd {
    fn exp(x: f32) -> f32 {
        x.exp()
    }
    fn pow10(x: f32) -> f32 {
        10f32.powf(x)
    }
    fn db(db: f32) -> f32 {
        if db <= -60.0 { 0.0 } else { 10f32.powf(db / 20.0) }
    }
}

const MAX_DELAY_MS: f32 = 100.0;
const MAX_RATE: f32 = 192_000.0;
const COPY_HIGHPASS_HZ: f32 = 120.0;

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

struct Coefs {
    lo: f32,
    hi: f32,
    level_db: f32,
    dynamics: f32,
    slew: f32,
    lp: f32,
    hp: f32,
    gain_glide: f32,
}
impl Coefs {
    fn new<M: Mat>(p: &P, sr: f32) -> Self {
        let lo = p[0].clamp(0.0, MAX_DELAY_MS);
        let hi = p[1].clamp(lo, MAX_DELAY_MS);
        let cutoff = 2000.0 * M::pow10(p[5].clamp(0.0, 1.0));
        Coefs {
            lo,
            hi,
            level_db: p[2].clamp(-60.0, 12.0),
            dynamics: p[4].clamp(0.0, 12.0),
            slew: p[3].clamp(0.0, 50.0) / 1731.0 * 1000.0 / sr,
            lp: 1.0 - M::exp(-TAU * cutoff / sr),
            hp: M::exp(-TAU * COPY_HIGHPASS_HZ / sr),
            gain_glide: 1.0 - M::exp(-1.0 / (0.25 * sr)),
        }
    }
}

struct Humanizer {
    rng: Rng,
    cur_ms: f32,
    target_ms: f32,
    until_target: u32,
    until_gain: u32,
    gain_db: f32,
    gain_target_db: f32,
    started: bool,
}
impl Humanizer {
    fn new(seed: u32) -> Self {
        Humanizer { rng: Rng(seed.max(1)), cur_ms: 0.0, target_ms: 0.0, until_target: 0, until_gain: 0, gain_db: 0.0, gain_target_db: 0.0, started: false }
    }
    fn step<M: Mat>(&mut self, k: &Coefs, sr: f32) -> (f32, f32) {
        let (lo, hi) = (k.lo, k.hi);
        if !self.started {
            self.started = true;
            self.cur_ms = self.rng.range(lo, hi);
            self.target_ms = self.cur_ms;
            self.gain_db = 0.0;
        }
        if self.until_target == 0 {
            self.target_ms = self.rng.range(lo, hi);
            self.until_target = (self.rng.range(0.4, 1.5) * sr) as u32;
        }
        self.until_target -= 1;
        self.target_ms = self.target_ms.clamp(lo, hi);
        if k.slew > 0.0 {
            let step = (self.target_ms - self.cur_ms).clamp(-k.slew, k.slew);
            self.cur_ms = (self.cur_ms + step).clamp(lo, hi);
        } else {
            self.cur_ms = (lo + hi) / 2.0;
        }
        if self.until_gain == 0 {
            self.gain_target_db = self.rng.range(-k.dynamics, k.dynamics);
            self.until_gain = (self.rng.range(0.3, 1.2) * sr) as u32;
        }
        self.until_gain -= 1;
        self.gain_db += (self.gain_target_db - self.gain_db) * k.gain_glide;
        (self.cur_ms, M::db(k.level_db + self.gain_db))
    }
}

#[derive(Default, Clone, Copy)]
struct CopyFilter {
    lowpass: f32,
    highpass_in: f32,
    highpass_out: f32,
}
impl CopyFilter {
    fn run(&mut self, x: f32, k: &Coefs) -> f32 {
        self.lowpass += (x - self.lowpass) * k.lp;
        let high = k.hp * (self.highpass_out + self.lowpass - self.highpass_in);
        self.highpass_in = self.lowpass;
        self.highpass_out = high;
        high
    }
}

/// Original com o mesmo sinal nos dois canais; devolve o canal 0.
fn referencia<M: Mat>(p: P, input: &[f32]) -> Vec<f32> {
    let sr = 48000.0f32;
    let len = (MAX_RATE * MAX_DELAY_MS / 1000.0) as usize + 4;
    let mut line = [vec![0.0f32; len], vec![0.0f32; len]];
    let mut pos = 0usize;
    let mut human = Humanizer::new(SEED);
    let mut filter = [CopyFilter::default(); 2];
    let k = Coefs::new::<M>(&p, sr);
    let mut out = vec![0.0f32; input.len()];
    for f in 0..input.len() {
        let (ms, g) = human.step::<M>(&k, sr);
        let d = (ms * sr / 1000.0).clamp(0.0, (len - 2) as f32);
        let read = pos as f32 + len as f32 - d;
        let i0 = read.floor() as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = read - read.floor();
        for c in 0..2 {
            let x = input[f];
            line[c][pos] = x;
            let wet = line[c][i0] * (1.0 - frac) + line[c][i1] * frac;
            let copy = filter[c].run(wet, &k) * g;
            if c == 0 {
                out[f] = x + copy;
            }
        }
        pos = (pos + 1) % len;
    }
    out
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

const CASOS: [P; 6] = [
    [12.0, 25.0, 0.0, 6.0, 1.5, 0.6],
    [5.0, 30.0, -6.0, 50.0, 12.0, 1.0],
    [20.0, 20.0, 3.0, 0.0, 0.0, 0.0],
    [0.0, 100.0, 0.0, 25.0, 6.0, 0.3],
    [30.0, 10.0, -60.0, 8.0, 1.5, 0.6], // max < min: max sobe ate min
    [40.0, 60.0, 12.0, 10.0, 3.0, 0.9],
];

// ---------------------------------------------------------------------------------------

#[test]
fn descritor() {
    let m = modulo();
    assert_eq!(m.desc.id, "com.leanos.delay");
    let esperado = [("min", 0.0, 100.0, 12.0), ("max", 0.0, 100.0, 25.0), ("level", -60.0, 12.0, 0.0), ("detune", 0.0, 50.0, 6.0), ("dynamics", 0.0, 12.0, 1.5), ("tone", 0.0, 1.0, 0.6)];
    assert_eq!(m.desc.params.len(), 6);
    for (d, e) in m.desc.params.iter().zip(esperado) {
        assert_eq!((d.name.as_str(), d.min, d.max, d.default), e);
    }
    assert_eq!((m.desc.block, m.desc.latency), (0, 0));
}

#[test]
fn identico_bit_a_bit_a_referencia_com_as_mesmas_funcoes() {
    let x = sinal(4 * 48000);
    for p in CASOS {
        let mut i = instancia(p, 64);
        let y = roda(&mut i, &x, 64);
        let r = referencia::<MatPlugin>(p, &x);
        assert_eq!(bits(&y), bits(&r), "{p:?}");
    }
}

#[test]
fn qualquer_tamanho_de_bloco_da_a_mesma_saida() {
    let x = sinal(48000);
    let mut base = None;
    for bloco in [1usize, 16, 32, 48, 64, 100, 128, 256] {
        let mut i = instancia(CASOS[0], bloco as u32);
        let y = bits(&roda(&mut i, &x, bloco));
        match &base {
            None => base = Some(y),
            Some(b) => assert_eq!(&y, b, "bloco {bloco}"),
        }
    }
}

#[test]
fn proximo_da_referencia_com_a_std() {
    let x = sinal(4 * 48000);
    for p in CASOS {
        let mut i = instancia(p, 64);
        let y = roda(&mut i, &x, 64);
        let r = referencia::<MatStd>(p, &x);
        let m = y.iter().zip(&r).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(m < 1e-3, "{p:?}: diferenca maxima {m} contra a referencia com a std");
    }
}

#[test]
fn atraso_fixo_e_exato() {
    // Faixa num ponto so, sem afinacao nem dinamica: a copia chega depois de 20 ms = 960 amostras, e antes disso so ha o original.
    let mut i = instancia([20.0, 20.0, 0.0, 0.0, 0.0, 1.0], 64);
    let mut x = vec![0.0f32; 4800];
    x[0] = 1.0;
    let y = roda(&mut i, &x, 64);
    assert_eq!(y[0], 1.0);
    assert!(y[1..960].iter().all(|&v| v == 0.0), "algo antes do atraso");
    assert!(y[960] != 0.0, "copia nao chegou em 960");
}

#[test]
fn nivel_mudo_deixa_so_o_original() {
    let x = sinal(24000);
    let mut i = instancia([12.0, 25.0, -60.0, 6.0, 1.5, 0.6], 64);
    assert_eq!(bits(&roda(&mut i, &x, 64)), bits(&x));
}

#[test]
fn o_atraso_passeia_dentro_da_faixa() {
    // Ruido branco: a cada 0,5 s acha o atraso da copia (correlacao de saida-entrada com a entrada) e confere a faixa.
    let n = 20 * 48000;
    let x = ruido(n, 4242, 0.3);
    let mut i = instancia([5.0, 30.0, 0.0, 50.0, 0.0, 1.0], 64);
    let y = roda(&mut i, &x, 64);
    let copia: Vec<f32> = y.iter().zip(&x).map(|(a, b)| a - b).collect();
    let (mut mn, mut mx, mut fortes) = (f32::MAX, f32::MIN, 0);
    let mut w = 48000usize; // pula o primeiro segundo
    while w + 1024 < n {
        let (mut melhor, mut lag_melhor) = (f32::MIN, 0usize);
        for lag in 100..1700usize {
            let s: f32 = (0..1024).map(|j| copia[w + j] * x[w + j - lag]).sum();
            if s > melhor {
                melhor = s;
                lag_melhor = lag;
            }
        }
        // Enquanto o atraso anda (ate 29 ms/s) a copia decorrela do ruido dentro da janela: so vale pico forte (parado).
        if melhor > 10.0 {
            let ms = lag_melhor as f32 / 48.0;
            mn = mn.min(ms);
            mx = mx.max(ms);
            fortes += 1;
        }
        w += 24000;
    }
    assert!(fortes >= 15, "poucas janelas com pico forte: {fortes}");
    assert!(mn >= 4.0 && mx <= 31.0, "atraso fora da faixa 5..30 ms: {mn}..{mx}");
    assert!(mx - mn > 3.0, "o atraso tem de variar: {mn}..{mx}");
}

#[test]
fn silencio_gera_silencio_e_sem_nan() {
    let mut i = instancia(CASOS[0], 64);
    assert!(roda(&mut i, &vec![0.0; 6400], 64).iter().all(|&v| v == 0.0));
    let x: Vec<f32> = (0..96000).map(|k| if k % 2 == 0 { 1.0e3 } else { -1.0e3 }).collect();
    for p in CASOS {
        let mut i = instancia(p, 64);
        assert!(roda(&mut i, &x, 64).iter().all(|v| v.is_finite()), "{p:?}");
    }
}

#[test]
fn parametros_nos_limites() {
    let m = modulo();
    let mut i = m.instance(&HOST, 48000.0, 64).unwrap();
    let x = sinal(9600);
    for (k, d) in m.desc.params.iter().enumerate() {
        for v in [d.min, d.default, d.max] {
            i.set_param(k as u32, v).unwrap();
            assert!(roda(&mut i, &x, 64).iter().all(|v| v.is_finite()), "{} = {v}", d.name);
        }
    }
}

#[test]
fn reset_repetivel() {
    let x = sinal(48000);
    let mut i = instancia(CASOS[1], 64);
    i.reset();
    let a = roda(&mut i, &x, 64);
    i.reset();
    let b = roda(&mut i, &x, 64);
    assert_eq!(bits(&a), bits(&b));
}
