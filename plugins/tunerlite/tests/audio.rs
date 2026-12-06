//! Teste de AUDIO do efeito: entrada conhecida -> saida esperada. Roda no PC:
//!   .\scripts\build.ps1 -Test      (ou: cargo test --release --target x86_64-pc-windows-msvc)
//! Hoje o plugin e um bypass, entao a saida esperada e a propria entrada. Ao escrever o seu efeito, ajuste
//! `esperado()` para a saida que ele deve produzir (a formula, ou numeros calculados a mao/em outra ferramenta)
//! e, se preciso, `TOLERANCIA`. Os tres sinais (impulso, senoide, degrau) pegam erros diferentes: atraso e
//! resposta ao impulso, ganho e fase em regime, e comportamento em mudanca brusca.
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use plg_tunerlite::TunerPlugin;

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
static TABLE: lops::PluginTable = lops::table::<TunerPlugin>();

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

// ---------- testes do Afinador ----------

fn instancia() -> lops::host::Instance {
    let m = unsafe { Module::from_table(&TABLE) }.expect("descritor valido");
    m.instance(&HOST, TAXA, 256).expect("instancia")
}

/// Tom com harmonicos, como uma corda (o mesmo do teste do original).
fn tom(freq: f32, n: usize, inicio: usize) -> Vec<f32> {
    (inicio..inicio + n)
        .map(|i| {
            let t = i as f32 / TAXA;
            let tau = std::f32::consts::TAU;
            0.5 * (tau * freq * t).sin() + 0.3 * (tau * 2.0 * freq * t).sin() + 0.2 * (tau * 3.0 * freq * t).sin()
        })
        .collect()
}

fn alimenta(p: &mut lops::host::Instance, x: &[f32], bloco: usize) -> Vec<f32> {
    let mut y = vec![0.0f32; x.len()];
    for (xi, yi) in x.chunks(bloco).zip(y.chunks_mut(bloco)) {
        p.process(xi, yi).unwrap();
    }
    y
}

fn leitura(p: &lops::host::Instance) -> (f32, f32, f32, f32) {
    (p.param(2).unwrap(), p.param(3).unwrap(), p.param(4).unwrap(), p.param(5).unwrap())
}

#[test]
fn desligado_nao_le_nada_e_o_audio_passa() {
    let mut p = instancia();
    let x = tom(110.0, 20000, 0);
    let y = alimenta(&mut p, &x, 64);
    assert!(x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits()));
    assert_eq!(leitura(&p), (0.0, -1.0, 0.0, 0.0));
}

#[test]
fn la2_dez_cents_acima_como_no_original() {
    let mut p = instancia();
    p.set_param(0, 1.0).unwrap();
    let f = 110.0 * 2f32.powf(10.0 / 1200.0);
    let x = tom(f, 30000, 0);
    let y = alimenta(&mut p, &x, 64);
    assert!(x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits()), "o audio passa intacto com o afinador ligado");
    let (freq, nota, cents, nivel) = leitura(&p);
    assert_eq!(nota, 45.0, "nota {nota}");
    assert!((cents - 10.0).abs() < 1.0, "cents {cents}");
    assert!((freq - f).abs() < 0.1, "freq {freq} (esperado {f})");
    assert!((nivel - 0.9).abs() < 0.15, "nivel {nivel}");
}

#[test]
fn mi2_vinte_cents_abaixo_e_la_de_referencia() {
    let mut p = instancia();
    p.set_param(0, 1.0).unwrap();
    let f = 82.407 * 2f32.powf(-20.0 / 1200.0);
    alimenta(&mut p, &tom(f, 30000, 0), 64);
    let (_, nota, cents, _) = leitura(&p);
    assert_eq!(nota, 40.0);
    assert!((cents + 20.0).abs() < 1.0, "cents {cents}");
    // a4 = 442: um la de 440 Hz fica 7,85 cents abaixo
    let mut q = instancia();
    q.set_param(0, 1.0).unwrap();
    q.set_param(1, 442.0).unwrap();
    alimenta(&mut q, &tom(440.0, 30000, 0), 64);
    let (_, nota, cents, _) = leitura(&q);
    assert_eq!(nota, 69.0);
    assert!((cents + 7.85).abs() < 1.0, "cents com a4=442: {cents}");
}

#[test]
fn silencio_e_ruido_baixo_nao_geram_leitura() {
    let mut p = instancia();
    p.set_param(0, 1.0).unwrap();
    alimenta(&mut p, &tom(220.0, 20000, 0), 64);
    assert!(leitura(&p).1 > 0.0);
    alimenta(&mut p, &vec![0.0f32; 20000], 64);
    let (freq, nota, _, _) = leitura(&p);
    assert_eq!((freq, nota), (0.0, -1.0), "depois de silencio nao ha leitura");
    // ruido de 0,001 de pico (< 0,005) tambem e silencio
    let ruido: Vec<f32> = (0..20000u32).map(|i| 0.001 * (((i.wrapping_mul(2654435761) >> 16) & 0xff) as f32 / 128.0 - 1.0)).collect();
    alimenta(&mut p, &ruido, 64);
    assert_eq!(leitura(&p).1, -1.0);
}

#[test]
fn acompanha_a_mudanca_de_nota_em_poucos_ms() {
    let mut p = instancia();
    p.set_param(0, 1.0).unwrap();
    alimenta(&mut p, &tom(110.0, 20000, 0), 64);
    assert_eq!(p.param(3).unwrap(), 45.0);
    // troca para sol 3 (196 Hz = nota 55); em ~250 ms (a janela de 85 ms + uma analise de 85 ms) a leitura segue
    alimenta(&mut p, &tom(196.0, 12000, 20000), 64);
    assert_eq!(p.param(3).unwrap(), 55.0, "leitura {:?}", leitura(&p));
}

#[test]
fn mesma_leitura_com_blocos_de_16_64_e_256() {
    let x = tom(146.83, 30000, 0); // re 3
    let mut lidas = vec![];
    for bloco in [16usize, 64, 256] {
        let mut p = instancia();
        p.set_param(0, 1.0).unwrap();
        alimenta(&mut p, &x, bloco);
        lidas.push(leitura(&p));
    }
    for l in &lidas {
        assert_eq!(l.1, 50.0, "re 3 = nota 50: {lidas:?}");
        assert!((l.0 - lidas[1].0).abs() < 0.2, "frequencias {lidas:?}");
    }
}

#[test]
fn desligar_limpa_a_leitura_e_as_leituras_nao_sao_gravaveis() {
    let mut p = instancia();
    p.set_param(0, 1.0).unwrap();
    alimenta(&mut p, &tom(220.0, 20000, 0), 64);
    let antes = leitura(&p);
    assert!(antes.1 > 0.0);
    p.set_param(3, 100.0).unwrap(); // tenta gravar a leitura: ignorado
    assert_eq!(p.param(3).unwrap(), antes.1);
    p.set_param(0, 0.0).unwrap();
    assert_eq!(leitura(&p), (0.0, -1.0, 0.0, 0.0), "desligado, sem leitura velha");
}

#[test]
fn conversoes_internas() {
    for (x, l2) in [(1.0f32, 0.0f32), (2.0, 1.0), (440.0 / 220.0, 1.0), (0.5, -1.0), (1.4142135, 0.5), (3.0, 1.5849625)] {
        assert!((plg_tunerlite::log2(x) - l2).abs() < 2e-5, "log2({x}) = {} (esperado {l2})", plg_tunerlite::log2(x));
    }
    assert_eq!(plg_tunerlite::nota_e_cents(440.0, 440.0).map(|(n, _)| n), Some(69));
    assert!(plg_tunerlite::nota_e_cents(1.0, 440.0).is_none(), "abaixo da nota 0");
}
