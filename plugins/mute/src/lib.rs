//! Plugin LOPS `com.leanos.mute`: interruptor de mudo. Porte mono do bloco "Mute" do PluginBoard (o bloco que passa o sinal
//! e que o LED vermelho bloqueia). Com `mute` = 0 passa o sinal sem tocar nele (bit a bit igual a entrada); com `mute` = 1
//! bloqueia. A troca e uma rampa linear de 5 ms (sem clique) e termina em 0 exato (silencio de verdade, sem cauda).
//!
//! Parametro: `mute` (0 = passa, 1 = bloqueia; qualquer valor >= 0,5 conta como mudo). Latencia 0, sem memoria alem da struct.
#![no_std]

use lops::{ParamDesc, Plugin, PluginDesc};

/// Duracao da rampa de ida e volta, em segundos.
const RAMPA_S: f32 = 0.005;

static PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"mute", c"", 0.0, 1.0, 0.0)];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.mute", c"Mute", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

pub struct MutePlugin {
    /// Valor do parametro como recebido (para `param`).
    valor: f32,
    /// Ganho alvo: 1 = passa, 0 = mudo.
    alvo: f32,
    /// Ganho atual (rampa linear ate o alvo).
    atual: f32,
    /// Passo da rampa por amostra.
    passo: f32,
}

impl Plugin for MutePlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        MutePlugin { valor: 0.0, alvo: 1.0, atual: 1.0, passo: 1.0 / (RAMPA_S * sample_rate).max(1.0) }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if index == 0 {
            self.valor = value;
            self.alvo = if value >= 0.5 { 0.0 } else { 1.0 };
        }
    }

    fn param(&self, _index: u32) -> f32 {
        self.valor
    }

    fn reset(&mut self) {
        // Mantem o parametro; ancora o ganho no alvo (sem rampa pendente).
        self.atual = self.alvo;
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        for (o, i) in output.iter_mut().zip(input) {
            if self.atual != self.alvo {
                // Rampa linear; termina exatamente no alvo.
                if self.atual < self.alvo {
                    self.atual = (self.atual + self.passo).min(self.alvo);
                } else {
                    self.atual = (self.atual - self.passo).max(self.alvo);
                }
            }
            // Estado estacionario "passa": a amostra sai intacta (nem multiplica por 1,0).
            *o = if self.atual == 1.0 { *i } else { *i * self.atual };
        }
    }
}
