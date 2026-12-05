//! Teste de AUDIO do efeito: entrada conhecida -> saida esperada. Roda no PC:
//!   .\scripts\build.ps1 -Test      (ou: cargo test --release --target x86_64-pc-windows-msvc)
//! Hoje o plugin e um bypass, entao a saida esperada e a propria entrada. Ao escrever o seu efeito, ajuste
//! `esperado()` para a saida que ele deve produzir (a formula, ou numeros calculados a mao/em outra ferramenta)
//! e, se preciso, `TOLERANCIA`. Os tres sinais (impulso, senoide, degrau) pegam erros diferentes: atraso e
//! resposta ao impulso, ganho e fase em regime, e comportamento em mudanca brusca.
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use plg_meter::MeterPlugin;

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
static TABLE: lops::PluginTable = lops::table::<MeterPlugin>();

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

// ---------- testes do Medidor ----------

fn instancia() -> lops::host::Instance {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    m.instance(&HOST, TAXA, 64).expect("instancia")
}

fn alimenta(p: &mut lops::host::Instance, x: &[f32]) -> Vec<f32> {
    let mut y = vec![0.0f32; x.len()];
    for (xi, yi) in x.chunks(64).zip(y.chunks_mut(64)) {
        p.process(xi, yi).unwrap();
    }
    y
}

fn seno(amp: f32, hz: f32, n: usize) -> Vec<f32> {
    (0..n).map(|i| amp * (2.0 * std::f32::consts::PI * hz * i as f32 / TAXA).sin()).collect()
}

#[test]
fn audio_passa_bit_a_bit() {
    let x = seno(0.8, 997.0, 4096);
    let mut p = instancia();
    let y = alimenta(&mut p, &x);
    assert!(x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits()));
}

#[test]
fn pico_e_rms_de_uma_senoide() {
    let mut p = instancia();
    alimenta(&mut p, &seno(0.5, 1000.0, 48000 * 2)); // 2 s: o RMS (constante de 300 ms) ja estabilizou
    let pico = p.param(1).unwrap();
    let rms = p.param(2).unwrap();
    // amplitude 0,5: pico = -6,02 dB; RMS = 0,5/raiz(2) = -9,03 dB
    assert!((pico - -6.02).abs() < 0.15, "pico {pico} dB (esperado -6,02)");
    assert!((rms - -9.03).abs() < 0.3, "rms {rms} dB (esperado -9,03)");
}

#[test]
fn silencio_le_menos_90_db() {
    let mut p = instancia();
    alimenta(&mut p, &vec![0.0f32; 1024]);
    assert_eq!(p.param(1).unwrap(), -90.0);
    assert_eq!(p.param(2).unwrap(), -90.0);
}

#[test]
fn pico_cai_com_o_release() {
    let mut p = instancia();
    p.set_param(0, 300.0).unwrap();
    let mut x = vec![0.0f32; 48000];
    x[0] = 1.0; // um impulso de pico 1,0 (0 dB)
    alimenta(&mut p, &x[..64]);
    assert!((p.param(1).unwrap() - 0.0).abs() < 0.2, "logo apos o impulso o pico e ~0 dB: {}", p.param(1).unwrap());
    // depois de uma constante de tempo (300 ms) o pico cai ~8,69 dB (1/e)
    alimenta(&mut p, &x[64..64 * 225]); // 225 blocos = 14400 amostras = 300 ms
    let apos = p.param(1).unwrap();
    assert!((apos - -8.69).abs() < 0.6, "apos 300 ms: {apos} dB (esperado ~ -8,69)");
}

#[test]
fn release_menor_cai_mais_rapido() {
    let mut a = instancia();
    let mut b = instancia();
    a.set_param(0, 50.0).unwrap();
    b.set_param(0, 1000.0).unwrap();
    let mut x = vec![0.0f32; 4800];
    x[0] = 1.0;
    alimenta(&mut a, &x);
    alimenta(&mut b, &x);
    assert!(a.param(1).unwrap() < b.param(1).unwrap() - 6.0, "50 ms cai bem mais que 1000 ms em 100 ms");
}

#[test]
fn leituras_nao_sao_gravaveis_e_nan_nao_contamina() {
    let mut p = instancia();
    alimenta(&mut p, &seno(0.5, 1000.0, 4800));
    let antes = p.param(1).unwrap();
    p.set_param(1, 12.0).unwrap(); // tenta gravar a leitura: ignorado
    assert_eq!(p.param(1).unwrap(), antes);
    let mut x = seno(0.5, 1000.0, 128);
    x[10] = f32::NAN;
    alimenta(&mut p, &x);
    assert!(p.param(1).unwrap().is_finite() && p.param(2).unwrap().is_finite());
}

#[test]
fn conversao_lin_para_db() {
    for (lin, db) in [(1.0f32, 0.0f32), (0.5, -6.0206), (0.1, -20.0), (0.001, -60.0), (2.0, 6.0206)] {
        let r = plg_meter::lin_para_db(lin);
        assert!((r - db).abs() < 0.01, "{lin} -> {r} dB (esperado {db})");
    }
}
