//! Plugin LOPS `com.leanos.meter`: medidor de pico e RMS. Porte mono do `AtomicPeak` do PluginBoard (engine/meter.rs),
//! trocando a leitura por atomico pela leitura do parametro: o audio passa SEM ALTERACAO (saida = entrada, bit a bit) e o
//! plugin expoe duas medidas em dB como parametros de LEITURA (`peak` e `rms`): quem quiser mostra-las le `param(1)` e `param(2)`.
//!
//! Parametros:
//! - `release` (ms, 10 a 5000, padrao 300): tempo de queda do pico (ataque instantaneo, queda exponencial).
//! - `peak` (dB, -90 a 12): pico atual. SO LEITURA (`set_param` o ignora). -90 = silencio.
//! - `rms` (dB, -90 a 12): nivel RMS numa janela exponencial de 300 ms. SO LEITURA.
//!
//! Diferenca para o original: o medidor do PluginBoard guarda o maior pico desde a ultima leitura e zera ao ler; aqui o
//! pico cai sozinho (`release`), entao a leitura nao depende de quem le nem de quando. Os valores sao atualizados uma vez por
//! bloco. Latencia 0; sem memoria alem da struct.
#![no_std]

use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx;

/// Janela do RMS, em segundos (constante de tempo).
const RMS_S: f32 = 0.3;
const PISO_DB: f32 = -90.0;

static PARAMS: [ParamDesc; 3] = [
    ParamDesc::new(c"release", c"ms", 10.0, 5000.0, 300.0),
    ParamDesc::new(c"peak", c"dB", PISO_DB, 12.0, PISO_DB),
    ParamDesc::new(c"rms", c"dB", PISO_DB, 12.0, PISO_DB),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.meter", c"Medidor", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

/// 20*log10(x), com piso em `PISO_DB`. Sem libm: ln(x) = e*ln2 + 2*atanh((m-1)/(m+1)), m em [1, 2).
pub fn lin_para_db(x: f32) -> f32 {
    if x <= 1.0e-5 {
        return PISO_DB;
    }
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xff) as i32 - 127;
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000); // [1, 2)
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    // 2*atanh(z) = 2*(z + z^3/3 + z^5/5 + z^7/7 + z^9/9); |z| <= 1/3: erro < 1e-6
    let ln_m = 2.0 * z * (1.0 + z2 * (1.0 / 3.0 + z2 * (1.0 / 5.0 + z2 * (1.0 / 7.0 + z2 * (1.0 / 9.0)))));
    let ln = e as f32 * core::f32::consts::LN_2 + ln_m;
    (ln * (20.0 / core::f32::consts::LN_10)).max(PISO_DB)
}

pub struct MeterPlugin {
    sample_rate: f32,
    release_ms: f32,
    /// Fator de queda do pico por amostra.
    queda: f32,
    /// Coeficiente do RMS (um polo sobre x^2).
    k_rms: f32,
    pico: f32,
    ms: f32,
    peak_db: f32,
    rms_db: f32,
}

impl MeterPlugin {
    fn calcula_queda(&mut self) {
        let n = (self.release_ms * 0.001 * self.sample_rate).max(1.0);
        self.queda = fx::exp(-1.0 / n as f64) as f32;
    }
}

impl Plugin for MeterPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        let mut p = MeterPlugin {
            sample_rate,
            release_ms: 300.0,
            queda: 0.0,
            k_rms: 1.0 - fx::exp(-1.0 / (RMS_S * sample_rate) as f64) as f32,
            pico: 0.0,
            ms: 0.0,
            peak_db: PISO_DB,
            rms_db: PISO_DB,
        };
        p.calcula_queda();
        p
    }

    fn set_param(&mut self, index: u32, value: f32) {
        // So `release` e ajustavel; `peak` e `rms` sao leituras.
        if index == 0 {
            self.release_ms = value.clamp(10.0, 5000.0);
            self.calcula_queda();
        }
    }

    fn param(&self, index: u32) -> f32 {
        match index {
            0 => self.release_ms,
            1 => self.peak_db,
            2 => self.rms_db,
            _ => 0.0,
        }
    }

    fn reset(&mut self) {
        self.pico = 0.0;
        self.ms = 0.0;
        self.peak_db = PISO_DB;
        self.rms_db = PISO_DB;
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        for (o, &x) in output.iter_mut().zip(input) {
            *o = x;
            let a = if x < 0.0 { -x } else { x };
            // Ataque instantaneo; queda exponencial.
            let caiu = self.pico * self.queda;
            self.pico = if a > caiu { a } else { caiu };
            self.ms += (x * x - self.ms) * self.k_rms;
        }
        // Leituras: uma vez por bloco. Valores nao finitos (entrada com NaN) nao contaminam o medidor.
        if !self.pico.is_finite() || !self.ms.is_finite() {
            self.pico = 0.0;
            self.ms = 0.0;
        }
        self.peak_db = lin_para_db(self.pico);
        self.rms_db = lin_para_db(fx::sqrt(self.ms as f64) as f32);
    }
}
