//! Plugin LOPS `com.leanos.tuner` (VARIANTE LEVE DE RESERVA, `tunerlite`): mesmo id, mesmos 6 parametros e mesmas leituras do
//! `tuner`, com um quarto do custo no pior caso. Entra no pacote SO se o Pi medir o `tuner` original acima de ~50% do orcamento.
//!
//! Parametros (identicos ao `tuner`): `on` (0/1, padrao 0), `a4` (400 a 480 Hz, 440), e as LEITURAS `freq` (Hz, 0 = sem leitura),
//! `note` (-1 a 127, -1 = sem leitura), `cents` (-50 a 50), `level` (0 a 1). O audio passa SEM ALTERACAO (bit a bit).
//!
//! O que muda para o original (so o calculo; a janela de 4096 amostras, 85 ms a 48 kHz, o limiar 0,15 e a porta de silencio 0,005
//! sao os mesmos):
//! 1. DECIMACAO POR 2: a analise roda sobre a media de cada par de amostras (metade da taxa, passa-baixas de 2 pontos). A janela
//!    decimada tem 2048 amostras e o atraso maximo 1024 (= 2048 amostras originais), entao a menor frequencia detectavel e a mesma do
//!    original (taxa/2048 ~ 23 Hz a 48 kHz). O custo da funcao de diferenca cai a 1/4 (metade das amostras x metade dos atrasos).
//! 2. SAIDA ANTECIPADA: o YIN para no primeiro minimo abaixo do limiar (o resultado e o mesmo de calcular todos os atrasos: o
//!    original descartava o resto). Uma nota de 110 Hz precisa de ~218 dos 1024 atrasos; uma de 440 Hz, de ~55.
//! 3. MENOS ATRASOS POR BLOCO: `frames/4` por chamada (o original fazia `frames/2`), e uma analise nova so a cada 4096 amostras
//!    (o original recomecava assim que terminava), entao o trabalho por bloco e menor e termina cedo.
//!
//! Perda de precisao: o periodo e medido em passos de 2 amostras originais (interpolacao parabolica sub-passo); os testes medem o
//! erro contra o original em varias notas (veja tests/audio.rs e o README). Memoria ~ 4096 + 2048 + 1024 floats (~28 KiB). Latencia 0.
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use lops::{ParamDesc, Plugin, PluginDesc};

/// Janela de analise na taxa original, em amostras.
pub const WINDOW: usize = 4096;
/// Janela decimada por 2 e o maior atraso (metade dela).
const DEC: usize = WINDOW / 2;
const HALF: usize = DEC / 2;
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

/// Fim do YIN: `d` valido em 0..`n` (normalizado); acha o primeiro minimo abaixo do limiar e devolve a frequencia.
/// `sr` e a taxa da serie analisada (a decimada).
pub fn yin_resultado(d: &[f32], n: usize, sr: f32) -> Option<f32> {
    let min_tau = ((sr / 1500.0) as usize).max(2);
    let mut tau = min_tau;
    while tau < n {
        if d[tau] < THRESHOLD {
            while tau + 1 < n && d[tau + 1] < d[tau] {
                tau += 1;
            }
            break;
        }
        tau += 1;
    }
    if tau >= n {
        return None;
    }
    let melhor = if tau > 0 && tau + 1 < n {
        let (a, b, c) = (d[tau - 1], d[tau], d[tau + 1]);
        let den = a + c - 2.0 * b;
        if den.abs() > f32::EPSILON { tau as f32 + (a - c) / (2.0 * den) } else { tau as f32 }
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
    /// Instantaneo decimado da janela sob analise e a funcao de diferenca do YIN.
    janela: Vec<f32>,
    d: Vec<f32>,
    /// Analise em andamento: proximo tau a calcular e soma acumulada (0 = ociosa).
    tau: usize,
    corrente: f32,
    nivel: f32,
    /// Primeiro atraso abaixo do limiar (0 = ainda nao achou).
    cand: usize,
    /// Amostras a esperar antes de uma nova analise (cadencia de 4096 amostras, ou silencio).
    espera: usize,
    /// Amostras desde o inicio da analise corrente.
    decorrido: usize,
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

    /// Termina a analise: `n` = quantos atrasos validos ha em `d`.
    fn conclui(&mut self, n: usize) {
        self.tau = 0;
        self.cand = 0;
        // cadencia: a proxima analise comeca WINDOW amostras depois do inicio desta
        self.espera = WINDOW.saturating_sub(self.decorrido);
        let f = yin_resultado(&self.d, n, self.sample_rate * 0.5);
        let l = f.and_then(|f| nota_e_cents(f, self.p[1]).map(|(nota, cents)| Leitura { freq_hz: f, nota, cents, nivel: self.nivel }));
        let nivel = self.nivel;
        self.publica(l, nivel);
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
            janela: vec![0.0; DEC],
            d: vec![0.0; HALF],
            tau: 0,
            corrente: 0.0,
            nivel: 0.0,
            cand: 0,
            espera: 0,
            decorrido: 0,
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
                    self.cand = 0;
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
        self.cand = 0;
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
            // Instantaneo da janela em ordem cronologica, decimado por 2 (media do par); nivel e porta de silencio.
            let mut nivel = 0.0f32;
            for i in 0..DEC {
                let a = self.anel[(self.pos + 2 * i) % WINDOW];
                let b = self.anel[(self.pos + 2 * i + 1) % WINDOW];
                self.janela[i] = 0.5 * (a + b);
                let (aa, ab) = (if a < 0.0 { -a } else { a }, if b < 0.0 { -b } else { b });
                if aa > nivel {
                    nivel = aa;
                }
                if ab > nivel {
                    nivel = ab;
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
            self.cand = 0;
            self.decorrido = 0;
        }
        self.decorrido += frames;
        // Calcula ate `frames/4` atrasos nesta chamada, parando no primeiro minimo abaixo do limiar.
        let min_tau = (((self.sample_rate * 0.5) / 1500.0) as usize).max(2);
        let ate = (self.tau + (frames / 4).max(1)).min(HALF);
        let mut tau = self.tau;
        while tau < ate {
            let mut soma = 0.0f32;
            for i in 0..HALF {
                let v = self.janela[i] - self.janela[i + tau];
                soma += v * v;
            }
            self.corrente += soma;
            self.d[tau] = if self.corrente > 0.0 { soma * tau as f32 / self.corrente } else { 1.0 };
            // saida antecipada: o primeiro atraso abaixo do limiar e o ponto de partida da descida; ela acaba quando d volta a subir.
            if tau >= min_tau {
                if self.cand == 0 {
                    if self.d[tau] < THRESHOLD {
                        self.cand = tau;
                    }
                } else if self.d[tau] >= self.d[tau - 1] {
                    // `d[0..=tau]` basta (d[tau] e o vizinho que a interpolacao precisa)
                    self.conclui(tau + 1);
                    return;
                }
            }
            tau += 1;
        }
        if tau < HALF {
            self.tau = tau;
            return;
        }
        self.conclui(HALF);
    }
}
