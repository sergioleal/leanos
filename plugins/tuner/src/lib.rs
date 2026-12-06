//! Plugin LOPS `com.leanos.tuner`: afinador. Porte mono do afinador do PluginBoard (engine/tuner.rs, algoritmo YIN com interpolacao
//! parabolica, janela de 4096 amostras, limiar 0,15, silencio abaixo de 0,005). O audio passa SEM ALTERACAO (bit a bit) e o
//! plugin expoe a leitura como parametros de LEITURA: quem quiser mostra-la le `param(2..=5)`.
//!
//! Parametros:
//! - `on` (0/1, padrao 0): liga a analise. Desligado nao ha custo e as leituras ficam em "sem leitura".
//! - `a4` (Hz, 400 a 480, padrao 440): referencia do la.
//! - `freq` (Hz, 0 a 2000): LEITURA, frequencia fundamental; 0 = sem leitura (silencio ou altura indefinida).
//! - `note` (-1 a 127): LEITURA, nota MIDI mais proxima (69 = la 4); -1 = sem leitura.
//! - `cents` (-50 a 50): LEITURA, desvio em cents em relacao a `note`.
//! - `level` (0 a 1): LEITURA, pico da janela analisada.
//!
//! Diferencas para o original (de proposito): a analise e ESPALHADA entre os blocos (a leitura original roda na thread da
//! interface; aqui precisa caber no tempo real): a cada bloco calcula ate `frames/2` atrasos (tau) da funcao de diferenca
//! do YIN (o custo por amostra e constante: ~1024 MACs por amostra de entrada, independente do tamanho do bloco) e uma leitura nova sai
//! a cada ~4096 amostras (85 ms a 48 kHz). A janela e um instantaneo (copia) feito no inicio de cada analise. A
//! conta de cada tau e a mesma do original (mesma ordem de soma), entao a leitura e a mesma para o mesmo sinal.
//! Memoria: ~ 4096*2 + 2048 floats (~40 KiB), alocada em `new`. Latencia 0.
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use lops::{ParamDesc, Plugin, PluginDesc};

/// Janela de analise, em amostras (a 48 kHz cobre ate ~45 Hz).
pub const WINDOW: usize = 4096;
/// Limiar do YIN (diferenca normalizada).
const THRESHOLD: f32 = 0.15;
/// Abaixo disto (pico na janela) e silencio: nao ha leitura.
const GATE: f32 = 0.005;

static PARAMS: [ParamDesc; 6] = [
    ParamDesc::new(c"on", c"", 0.0, 1.0, 0.0),
    ParamDesc::new(c"a4", c"Hz", 400.0, 480.0, 440.0),
    ParamDesc::new(c"freq", c"Hz", 0.0, 2000.0, 0.0),
    ParamDesc::new(c"note", c"", -1.0, 127.0, -1.0),
    ParamDesc::new(c"cents", c"cents", -50.0, 50.0, 0.0),
    ParamDesc::new(c"level", c"", 0.0, 1.0, 0.0),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.tuner", c"Afinador", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

/// log2(x) para x > 0, sem libm: expoente + 2*atanh((m-1)/(m+1))/ln2 com m em [1, 2). Erro < 2e-6.
pub fn log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xff) as i32 - 127;
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let ln_m = 2.0 * z * (1.0 + z2 * (1.0 / 3.0 + z2 * (1.0 / 5.0 + z2 * (1.0 / 7.0 + z2 * (1.0 / 9.0)))));
    e as f32 + ln_m * core::f32::consts::LOG2_E
}

/// Arredonda para o inteiro mais proximo (metade para longe de zero).
fn arredonda(x: f32) -> f32 {
    if x >= 0.0 {
        (x + 0.5) as i32 as f32
    } else {
        -((-x + 0.5) as i32 as f32)
    }
}

/// Leitura do afinador.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leitura {
    pub freq_hz: f32,
    /// Nota MIDI mais proxima (69 = la 4).
    pub nota: i32,
    /// Desvio em cents em relacao a `nota` (-50 ..= +50).
    pub cents: f32,
    /// Pico da janela analisada (0..1).
    pub nivel: f32,
}

/// Fim do YIN: dado `d` completo (normalizado), acha o primeiro minimo abaixo do limiar e devolve a frequencia.
pub fn yin_resultado(d: &[f32], half: usize, sr: f32) -> Option<f32> {
    let min_tau = ((sr / 1500.0) as usize).max(2);
    let mut tau = min_tau;
    while tau < half {
        if d[tau] < THRESHOLD {
            while tau + 1 < half && d[tau + 1] < d[tau] {
                tau += 1;
            }
            break;
        }
        tau += 1;
    }
    if tau >= half {
        return None;
    }
    let melhor = if tau > 0 && tau + 1 < half {
        let (a, b, c) = (d[tau - 1], d[tau], d[tau + 1]);
        let den = a + c - 2.0 * b;
        if den.abs() > f32::EPSILON {
            tau as f32 + (a - c) / (2.0 * den)
        } else {
            tau as f32
        }
    } else {
        tau as f32
    };
    Some(sr / melhor)
}

/// Converte a frequencia em nota/cents (a4 = referencia do la). None fora de 0..=127.
pub fn nota_e_cents(freq_hz: f32, a4: f32) -> Option<(i32, f32)> {
    let midi = 69.0 + 12.0 * log2(freq_hz / a4);
    let nota = arredonda(midi);
    if !(0.0..=127.0).contains(&nota) {
        return None;
    }
    Some((nota as i32, (midi - nota) * 100.0))
}

pub struct TunerPlugin {
    sample_rate: f32,
    p: [f32; 6],
    /// Ultimas WINDOW amostras (circular) e quantas ja entraram (ate WINDOW).
    anel: Vec<f32>,
    pos: usize,
    preenchido: usize,
    /// Instantaneo da janela sob analise e a funcao de diferenca do YIN.
    janela: Vec<f32>,
    d: Vec<f32>,
    /// Analise em andamento: proximo tau a calcular e soma acumulada (0 = ociosa).
    tau: usize,
    corrente: f32,
    nivel: f32,
    /// Amostras a esperar antes de uma nova analise (silencio).
    espera: usize,
    leitura: Option<Leitura>,
}

impl TunerPlugin {
    fn publica(&mut self, l: Option<Leitura>, nivel: f32) {
        self.leitura = l;
        match l {
            Some(l) => {
                self.p[2] = l.freq_hz;
                self.p[3] = l.nota as f32;
                self.p[4] = l.cents;
                self.p[5] = l.nivel;
            }
            None => {
                self.p[2] = 0.0;
                self.p[3] = -1.0;
                self.p[4] = 0.0;
                self.p[5] = nivel;
            }
        }
    }

    fn limpa_leitura(&mut self) {
        self.publica(None, 0.0);
    }
}

impl Plugin for TunerPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        TunerPlugin {
            sample_rate,
            p: [0.0, 440.0, 0.0, -1.0, 0.0, 0.0],
            anel: vec![0.0; WINDOW],
            pos: 0,
            preenchido: 0,
            janela: vec![0.0; WINDOW],
            d: vec![0.0; WINDOW / 2],
            tau: 0,
            corrente: 0.0,
            nivel: 0.0,
            espera: 0,
            leitura: None,
        }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        match index {
            0 => {
                let on = value >= 0.5;
                if !on && self.p[0] >= 0.5 {
                    // desligar: limpa a janela, a analise e a leitura (nao deixa leitura velha)
                    self.preenchido = 0;
                    self.tau = 0;
                    self.espera = 0;
                    self.limpa_leitura();
                }
                self.p[0] = if on { 1.0 } else { 0.0 };
            }
            1 => self.p[1] = value.clamp(400.0, 480.0),
            _ => {} // freq, note, cents e level sao leituras
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        self.preenchido = 0;
        self.pos = 0;
        self.tau = 0;
        self.espera = 0;
        self.anel.fill(0.0);
        self.limpa_leitura();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let on = self.p[0] >= 0.5;
        for (o, &x) in output.iter_mut().zip(input) {
            *o = x;
            if on {
                self.anel[self.pos] = x;
                self.pos += 1;
                if self.pos == WINDOW {
                    self.pos = 0;
                }
            }
        }
        if !on {
            return;
        }
        let frames = input.len().min(output.len());
        self.preenchido = (self.preenchido + frames).min(WINDOW);
        if self.tau == 0 {
            self.espera = self.espera.saturating_sub(frames);
            if self.espera > 0 || self.preenchido < WINDOW {
                return;
            }
            // Instantaneo da janela, em ordem cronologica; nivel e porta de silencio.
            let mut nivel = 0.0f32;
            for i in 0..WINDOW {
                let s = self.anel[(self.pos + i) % WINDOW];
                self.janela[i] = s;
                let a = if s < 0.0 { -s } else { s };
                if a > nivel {
                    nivel = a;
                }
            }
            if !(nivel >= GATE) {
                self.publica(None, nivel);
                self.espera = WINDOW / 2;
                return;
            }
            self.nivel = nivel;
            self.d[0] = 1.0;
            self.corrente = 0.0;
            self.tau = 1;
        }
        // Calcula ate `frames/2` atrasos nesta chamada (custo por amostra constante).
        let half = WINDOW / 2;
        let ate = (self.tau + (frames / 2).max(1)).min(half);
        let mut tau = self.tau;
        while tau < ate {
            let mut soma = 0.0f32;
            for i in 0..half {
                let v = self.janela[i] - self.janela[i + tau];
                soma += v * v;
            }
            self.corrente += soma;
            self.d[tau] = if self.corrente > 0.0 { soma * tau as f32 / self.corrente } else { 1.0 };
            tau += 1;
        }
        if tau < half {
            self.tau = tau;
            return;
        }
        // Fim da analise: publica e recomeca no proximo bloco.
        self.tau = 0;
        let l = yin_resultado(&self.d, half, self.sample_rate).and_then(|f| {
            nota_e_cents(f, self.p[1]).map(|(nota, cents)| Leitura { freq_hz: f, nota, cents, nivel: self.nivel })
        });
        let nivel = self.nivel;
        self.publica(l, nivel);
    }
}
