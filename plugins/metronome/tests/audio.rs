//! Teste de AUDIO do efeito: entrada conhecida -> saida esperada. Roda no PC:
//!   .\scripts\build.ps1 -Test      (ou: cargo test --release --target x86_64-pc-windows-msvc)
//! Hoje o plugin e um bypass, entao a saida esperada e a propria entrada. Ao escrever o seu efeito, ajuste
//! `esperado()` para a saida que ele deve produzir (a formula, ou numeros calculados a mao/em outra ferramenta)
//! e, se preciso, `TOLERANCIA`. Os tres sinais (impulso, senoide, degrau) pegam erros diferentes: atraso e
//! resposta ao impulso, ganho e fase em regime, e comportamento em mudanca brusca.
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use plg_metronome::MetronomePlugin;

/// Maior diferenca aceita entre a saida do plugin e a esperada (amplitude, 1.0 = fundo de escala).
const TOLERANCIA: f32 = 1.0e-4;
const TAXA: f32 = 48000.0;

/// >>> TROQUE AQUI pela saida que o seu efeito deve gerar para a entrada `x` (a mesma duracao). <<<
/// Hoje: bypass.
fn esperado(x: &[f32]) -> Vec<f32> {
    x.to_vec()
}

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
static TABLE: lops::PluginTable = lops::table::<MetronomePlugin>();

/// Passa `x` pelo plugin em blocos de `bloco` amostras (como o rig faz) e devolve a saida inteira.
fn roda(x: &[f32], bloco: usize) -> Vec<f32> {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    let mut p = m.instance(&HOST, TAXA, bloco as u32).expect("instancia");
    let mut y = vec![0.0f32; x.len()];
    for (xi, yi) in x.chunks(bloco).zip(y.chunks_mut(bloco)) {
        p.process(xi, yi).expect("process");
    }
    y
}

/// Falha mostrando em que amostra a saida se afastou do esperado.
fn confere(nome: &str, x: &[f32], y: &[f32]) {
    let e = esperado(x);
    assert_eq!(y.len(), e.len(), "{nome}: tamanho da saida");
    for (i, (a, b)) in y.iter().zip(&e).enumerate() {
        assert!(
            (a - b).abs() <= TOLERANCIA,
            "{nome}: amostra {i}: saiu {a}, esperado {b} (tolerancia {TOLERANCIA})"
        );
    }
}

#[test]
fn impulso() {
    let mut x = vec![0.0f32; 512];
    x[0] = 1.0;
    confere("impulso", &x, &roda(&x, 64));
}

#[test]
fn senoide_1khz() {
    let x: Vec<f32> = (0..1024).map(|n| 0.5 * (2.0 * std::f32::consts::PI * 1000.0 * n as f32 / TAXA).sin()).collect();
    confere("senoide 1 kHz", &x, &roda(&x, 64));
}

#[test]
fn degrau() {
    let x: Vec<f32> = (0..512).map(|n| if n < 100 { 0.0 } else { 0.25 }).collect();
    confere("degrau", &x, &roda(&x, 64));
}

/// O resultado nao pode depender do tamanho do bloco (o rig usa 16, 32, 64...; o contrato aceita 1 a 256).
#[test]
fn independe_do_tamanho_do_bloco() {
    let x: Vec<f32> = (0..1024).map(|n| 0.5 * (2.0 * std::f32::consts::PI * 440.0 * n as f32 / TAXA).sin()).collect();
    let ref64 = roda(&x, 64);
    for bloco in [1usize, 16, 32, 128, 256] {
        let y = roda(&x, bloco);
        for (i, (a, b)) in y.iter().zip(&ref64).enumerate() {
            assert!((a - b).abs() <= TOLERANCIA, "bloco {bloco}: amostra {i}: {a} contra {b} com bloco 64");
        }
    }
}

// ---------- testes do Metronomo ----------

fn instancia() -> lops::host::Instance {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    m.instance(&HOST, TAXA, 64).expect("instancia")
}

/// Liga o metronomo com os parametros dados (indices: on, bpm, beats, unit, groups, accent, volume, restart).
fn liga(p: &mut lops::host::Instance, bpm: f32, beats: f32, unit: f32, groups: f32, accent: f32, volume_db: f32) {
    for (i, v) in [(0u32, 1.0f32), (1, bpm), (2, beats), (3, unit), (4, groups), (5, accent), (6, volume_db)] {
        p.set_param(i, v).unwrap();
    }
}

fn roda_n(p: &mut lops::host::Instance, n: usize, entrada: f32) -> Vec<f32> {
    let x = vec![entrada; n];
    let mut y = vec![0.0f32; n];
    for (xi, yi) in x.chunks(64).zip(y.chunks_mut(64)) {
        p.process(xi, yi).unwrap();
    }
    y
}

/// Inicios de clique: amostras onde o sinal sai de 100+ amostras de silencio exato.
fn inicios(y: &[f32]) -> Vec<usize> {
    let mut out = vec![];
    let mut zeros = 1000usize; // comeca "em silencio"
    for (i, &v) in y.iter().enumerate() {
        if v == 0.0 {
            zeros += 1;
        } else {
            if zeros >= 100 {
                out.push(i);
            }
            zeros = 0;
        }
    }
    out
}

fn pico(y: &[f32], de: usize, ate: usize) -> f32 {
    y[de..ate].iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

/// Modelo de referencia do original (engine/metronome.rs), em f64 com `sin` por amostra: so um canal.
fn referencia(n: usize, bpm: f64, beats: u32, unit: f64, groups: u32, accent: bool, vol_lin: f64) -> Vec<f32> {
    let sr = TAXA as f64;
    let decay = (-6.9 / (0.035 * sr)).exp();
    let period = 60.0 * sr / bpm * 4.0 / unit;
    let (mut until, mut beat, mut phase, mut step, mut env, mut gain) = (0.0f64, 0u32, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let tau = std::f64::consts::TAU;
    let mut out = vec![0.0f32; n];
    for o in out.iter_mut() {
        if until <= 0.0 {
            let ac = accent && beats > 1 && beat == 0;
            let gr = accent && beat > 0 && groups & (1 << beat) != 0;
            let (f, g) = if ac { (1600.0, 1.0) } else if gr { (1300.0, 0.85) } else { (1000.0, 0.7) };
            step = tau * f / sr;
            phase = 0.0;
            env = 1.0;
            gain = g;
            beat = (beat + 1) % beats;
            until += period;
        }
        until -= 1.0;
        if env > 1e-4 {
            *o = (phase.sin() * env * gain * vol_lin) as f32;
            phase += step;
            if phase >= tau {
                phase -= tau;
            }
            env *= decay;
        }
    }
    out
}

#[test]
fn desligado_o_audio_passa_intacto() {
    let mut p = instancia();
    let x: Vec<f32> = (0..2048).map(|n| 0.4 * (n as f32 * 0.05).sin()).collect();
    let mut y = vec![0.0f32; x.len()];
    for (xi, yi) in x.chunks(64).zip(y.chunks_mut(64)) {
        p.process(xi, yi).unwrap();
    }
    assert!(x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits()));
}

#[test]
fn um_clique_por_tempo_a_120_bpm() {
    let mut p = instancia();
    liga(&mut p, 120.0, 4.0, 4.0, 0.0, 1.0, -6.0206);
    let y = roda_n(&mut p, 96_000, 0.0); // 2 s
    let ini = inicios(&y);
    // o 1o clique comeca em sin(0) = 0: o primeiro valor nao nulo vem na amostra 1; depois a cada 24000 (500 ms)
    assert_eq!(ini.len(), 4, "4 tempos em 2 s: {ini:?}");
    for (k, i) in ini.iter().enumerate() {
        assert!((*i as i64 - (k * 24000) as i64).abs() <= 2, "tempo {k} em {i}");
    }
    assert_eq!(y[30_000], 0.0, "entre cliques e silencio exato");
}

#[test]
fn colcheia_dobra_a_taxa_e_compasso_7_8() {
    let mut p = instancia();
    liga(&mut p, 120.0, 7.0, 8.0, 21.0, 1.0, -6.0206);
    let y = roda_n(&mut p, 48_000, 0.0); // 1 s, colcheias a 120 seminimas/min = 4 cliques
    assert_eq!(inicios(&y).len(), 4);
}

#[test]
fn acento_do_1_e_dos_grupos() {
    let mut p = instancia();
    // 7/8 em 2+2+3: grupos nos tempos 0, 2, 4 (mascara 0b10101 = 21); volume 0 dB
    liga(&mut p, 240.0, 7.0, 8.0, 21.0, 1.0, 0.0);
    let y = roda_n(&mut p, 48_000, 0.0); // periodo 3000 amostras
    let ini = inicios(&y);
    let amp = |k: usize| pico(&y, ini[k], ini[k] + 400);
    assert!(ini.len() >= 6);
    // tempo 1 (acento, 1,0) > grupo (0,85) > normal (0,7)
    assert!(amp(0) > amp(2) && amp(2) > amp(1), "1o {} grupo {} normal {}", amp(0), amp(2), amp(1));
    assert!((amp(1) / amp(0) - 0.7).abs() < 0.03, "normal/acento {}", amp(1) / amp(0));
    assert!((amp(2) / amp(0) - 0.85).abs() < 0.03, "grupo/acento {}", amp(2) / amp(0));
}

#[test]
fn igual_ao_modelo_do_original() {
    for (bpm, beats, unit, groups, accent) in [(120.0f32, 4u32, 4.0f32, 0u32, true), (97.0, 7, 8.0, 21, true), (200.0, 3, 4.0, 0, false)] {
        let mut p = instancia();
        liga(&mut p, bpm, beats as f32, unit, groups as f32, if accent { 1.0 } else { 0.0 }, 20.0 * 0.5f32.log10());
        let y = roda_n(&mut p, 48_000, 0.0);
        let r = referencia(48_000, bpm as f64, beats, unit as f64, groups, accent, 0.5);
        let maior = y.iter().zip(&r).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(maior < 2.0e-4, "bpm {bpm} {beats}/{unit}: maior diferenca {maior}");
    }
}

#[test]
fn soma_ao_sinal_de_entrada() {
    let mut p = instancia();
    liga(&mut p, 120.0, 4.0, 4.0, 0.0, 1.0, -6.0206);
    let com = roda_n(&mut p, 4800, 0.25);
    let mut q = instancia();
    let sem = roda_n(&mut q, 4800, 0.25);
    assert!(sem.iter().all(|&v| v == 0.25));
    assert!(com.iter().zip(&sem).any(|(a, b)| (a - b).abs() > 0.1), "o clique soma ao sinal");
}

#[test]
fn ao_desligar_o_clique_termina_de_soar() {
    let mut p = instancia();
    liga(&mut p, 120.0, 4.0, 4.0, 0.0, 1.0, 0.0);
    roda_n(&mut p, 100, 0.0); // dispara o 1o clique
    p.set_param(0, 0.0).unwrap();
    let y = roda_n(&mut p, 6400, 0.0);
    assert!(y[..200].iter().any(|&v| v != 0.0), "o clique em curso continua");
    assert!(y[3000..].iter().all(|&v| v == 0.0), "e some (nenhum clique novo)");
}

#[test]
fn restart_recomeca_no_tempo_1() {
    let mut p = instancia();
    liga(&mut p, 60.0, 4.0, 4.0, 0.0, 1.0, 0.0); // 1 tempo por segundo
    let a = roda_n(&mut p, 48_000 + 48_000 / 2, 0.0); // 1,5 s: cliques em 0 e 1 s (o 2o, normal)
    let ini = inicios(&a);
    assert_eq!(ini.len(), 2);
    p.set_param(7, 1.0).unwrap();
    let b = roda_n(&mut p, 4800, 0.0);
    assert!(b[..64].iter().any(|&v| v != 0.0) || b[64..200].iter().any(|&v| v != 0.0), "o restart dispara na hora um clique de acento");
    let ref_acento = pico(&a, ini[0], ini[0] + 400);
    assert!((pico(&b, 0, 400) - ref_acento).abs() < 0.02, "e e o acento do tempo 1");
}

#[test]
fn bpm_e_compasso_nos_limites_sem_travar() {
    let mut p = instancia();
    liga(&mut p, 300.0, 32.0, 32.0, 16_777_215.0, 1.0, 6.0);
    let y = roda_n(&mut p, 48_000, 0.0);
    assert!(y.iter().all(|v| v.is_finite() && v.abs() < 3.0));
    liga(&mut p, 20.0, 1.0, 1.0, 0.0, 0.0, -60.0);
    let y = roda_n(&mut p, 48_000, 0.0);
    assert!(y.iter().all(|v| v.is_finite()));
}
