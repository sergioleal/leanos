//! Teste de AUDIO do efeito: entrada conhecida -> saida esperada. Roda no PC:
//!   .\scripts\build.ps1 -Test      (ou: cargo test --release --target x86_64-pc-windows-msvc)
//! Hoje o plugin e um bypass, entao a saida esperada e a propria entrada. Ao escrever o seu efeito, ajuste
//! `esperado()` para a saida que ele deve produzir (a formula, ou numeros calculados a mao/em outra ferramenta)
//! e, se preciso, `TOLERANCIA`. Os tres sinais (impulso, senoide, degrau) pegam erros diferentes: atraso e
//! resposta ao impulso, ganho e fase em regime, e comportamento em mudanca brusca.
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use plg_mute::MutePlugin;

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
static TABLE: lops::PluginTable = lops::table::<MutePlugin>();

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

// ---------- testes do Mute ----------

fn novo() -> impl FnMut(Option<f32>, &[f32]) -> Vec<f32> {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    let mut p = m.instance(&HOST, TAXA, 64).expect("instancia");
    move |mute: Option<f32>, x: &[f32]| {
        if let Some(v) = mute {
            p.set_param(0, v).unwrap();
        }
        let mut y = vec![0.0f32; x.len()];
        for (xi, yi) in x.chunks(64).zip(y.chunks_mut(64)) {
            p.process(xi, yi).unwrap();
        }
        y
    }
}

#[test]
fn passa_bit_a_bit_com_mute_desligado() {
    let x: Vec<f32> = (0..1024).map(|n| 0.7 * (n as f32 * 0.03).sin()).collect();
    let mut p = novo();
    let y = p(None, &x);
    assert!(x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits()), "o sinal tem de sair intacto");
}

#[test]
fn mudo_em_5_ms_e_depois_silencio_exato() {
    let x = vec![0.5f32; 1024];
    let mut p = novo();
    let y = p(Some(1.0), &x);
    // rampa linear de 5 ms = 240 amostras a 48 kHz, sempre descendo, terminando em 0 exato
    assert!(y[0] < 0.5 && y[0] > 0.49, "a rampa comeca suave: {}", y[0]);
    assert!(y.windows(2).all(|w| w[1] <= w[0]), "a rampa so desce");
    let zero = y.iter().position(|&v| v == 0.0).expect("chega a zero");
    assert!((238..=242).contains(&zero), "a rampa dura ~240 amostras (5 ms), durou {zero}");
    assert!(y[zero..].iter().all(|&v| v == 0.0), "depois da rampa e silencio exato");
}

#[test]
fn volta_a_passar_sem_clique() {
    let x = vec![0.5f32; 2048];
    let mut p = novo();
    p(Some(1.0), &x);
    let y = p(Some(0.0), &x);
    let maior_degrau = y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    assert!(maior_degrau < 0.5 / 200.0, "degrau maximo {maior_degrau}: a subida tem de ser suave");
    let cheio = y.iter().position(|&v| v == 0.5).expect("volta ao nivel original");
    assert!((238..=243).contains(&cheio), "subida de ~5 ms, levou {cheio}");
    assert!(y[cheio..].iter().all(|&v| v == 0.5));
}

#[test]
fn reset_mantem_o_parametro() {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    let mut p = m.instance(&HOST, TAXA, 64).expect("instancia");
    p.set_param(0, 1.0).unwrap();
    p.reset();
    let x = vec![0.5f32; 64];
    let mut y = vec![1.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert!(y.iter().all(|&v| v == 0.0), "depois do reset o mudo continua valendo, sem rampa");
}
