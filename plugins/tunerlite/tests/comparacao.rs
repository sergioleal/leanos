//! Compara a variante leve (`plg_tunerlite`) com o `tuner` original (`plg_tuner`) em varias notas: erro em cents contra a
//! frequencia verdadeira, diferenca entre os dois e a menor frequencia detectada. Rode com `-- --nocapture` para ver a tabela.
use lops::host::Instance;
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};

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
static LEVE: lops::PluginTable = lops::table::<plg_tunerlite::TunerPlugin>();
static ORIG: lops::PluginTable = lops::table::<plg_tuner::TunerPlugin>();

const TAXA: f32 = 48000.0;

fn inst(t: &'static lops::PluginTable, bloco: u32) -> Instance {
    let m = unsafe { Module::from_table(t) }.expect("descritor");
    let mut p = m.instance(&HOST, TAXA, bloco).expect("instancia");
    p.set_param(0, 1.0).unwrap();
    p
}

fn tom(freq: f32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = i as f32 / TAXA;
            let w = std::f32::consts::TAU * freq * t;
            0.5 * w.sin() + 0.3 * (2.0 * w).sin() + 0.2 * (3.0 * w).sin()
        })
        .collect()
}

/// Devolve (freq lida, cents de erro contra a verdadeira) ou None se sem leitura.
fn le(p: &mut Instance, f: f32, bloco: usize) -> Option<(f32, f32)> {
    let x = tom(f, 40000);
    let mut y = vec![0.0f32; bloco];
    for c in x.chunks(bloco) {
        p.process(c, &mut y[..c.len()]).unwrap();
    }
    let lida = p.param(2).unwrap();
    if lida == 0.0 { None } else { Some((lida, 1200.0 * (lida / f).log2())) }
}

const NOTAS: [f32; 16] = [30.87, 41.20, 55.0, 82.41, 110.0, 146.83, 196.0, 261.63, 329.63, 440.0, 523.25, 659.26, 880.0, 1046.5, 1318.5, 1500.0];

#[test]
fn tabela_de_erro_leve_x_original() {
    println!("{:>8} | {:>22} | {:>22}", "Hz", "original (Hz, cents)", "leve (Hz, cents)");
    let (mut pior_leve, mut pior_orig) = (0.0f32, 0.0f32);
    for f in NOTAS {
        let o = le(&mut inst(&ORIG, 64), f, 64);
        let l = le(&mut inst(&LEVE, 64), f, 64);
        let fmt = |r: Option<(f32, f32)>| r.map(|(h, c)| format!("{h:9.3} {c:+7.2}")).unwrap_or_else(|| "      sem leitura".into());
        println!("{f:8.2} | {:>22} | {:>22}", fmt(o), fmt(l));
        if (41.0..=1100.0).contains(&f) {
            let (o, l) = (o.expect("original le"), l.expect("leve le"));
            pior_orig = pior_orig.max(o.1.abs());
            pior_leve = pior_leve.max(l.1.abs());
            // ate 700 Hz (todas as cordas de guitarra/baixo e o registro de voz) o erro fica abaixo de 1 cent; acima, abaixo de 2
            let limite = if f <= 700.0 { 1.0 } else { 2.0 };
            assert!(l.1.abs() < limite, "leve a {f} Hz: erro {:+.2} cents", l.1);
        }
    }
    println!("pior erro de 41 a 1100 Hz (acima: 1318 Hz = +2,98 cents no leve, ver README): original {pior_orig:.2} cents, leve {pior_leve:.2} cents");
}

#[test]
fn varredura_fina_leve_x_original() {
    // 82 a 1000 Hz em passos de ~7%: erro maximo do leve e diferenca maxima entre os dois (limite de 1 cent so ate 700 Hz)
    let (mut max_leve, mut max_dif, mut n, mut max_ate700) = (0.0f32, 0.0f32, 0, 0.0f32);
    let mut f = 82.0f32;
    while f < 1000.0 {
        let o = le(&mut inst(&ORIG, 64), f, 64).expect("orig");
        let l = le(&mut inst(&LEVE, 64), f, 64).expect("leve");
        max_leve = max_leve.max(l.1.abs());
        if f <= 700.0 {
            max_ate700 = max_ate700.max(l.1.abs());
        }
        max_dif = max_dif.max((l.1 - o.1).abs());
        n += 1;
        f *= 1.0717;
    }
    println!("{n} tons de 82 a 1000 Hz: erro maximo do leve {max_leve:.2} cents; diferenca maxima leve-original {max_dif:.2} cents");
    println!("ate 700 Hz: erro maximo {max_ate700:.2} cents");
    assert!(max_ate700 < 1.0, "erro maximo ate 700 Hz: {max_ate700}");
    assert!(max_leve < 2.0, "erro maximo {max_leve}");
}

#[test]
fn leve_mesma_leitura_em_blocos_16_64_256() {
    for f in [110.0f32, 196.0, 440.0] {
        let a = le(&mut inst(&LEVE, 256), f, 16).unwrap();
        let b = le(&mut inst(&LEVE, 256), f, 64).unwrap();
        let c = le(&mut inst(&LEVE, 256), f, 256).unwrap();
        assert!((a.0 - b.0).abs() < 0.2 && (b.0 - c.0).abs() < 0.2, "{f}: {a:?} {b:?} {c:?}");
    }
}

#[test]
fn menor_frequencia_detectada() {
    // varre de 18 a 45 Hz (passo de 1 Hz) e anota a menor frequencia lida com erro < 5 cents, nos dois
    for (nome, t) in [("original", &ORIG), ("leve", &LEVE)] {
        let mut menor = None;
        let mut f = 45.0f32;
        while f >= 18.0 {
            match le(&mut inst(t, 64), f, 64) {
                Some((_, c)) if c.abs() < 5.0 => menor = Some(f),
                _ => {}
            }
            f -= 1.0;
        }
        println!("{nome}: menor frequencia lida com erro < 5 cents: {menor:?} Hz");
        assert!(menor.is_some_and(|m| m <= 31.0), "{nome}: {menor:?}");
    }
}

/// Varredura de afinacao: A2 (110 Hz) e E4 (329,63 Hz) de -50 a +50 cents em passos de 10: erro em cents da frequencia lida contra a verdadeira.
#[test]
fn varredura_de_afinacao_em_cents() {
    println!("base | desvio (cents) | original: erro (cents) | leve: erro (cents)");
    let (mut pior_o, mut pior_l) = (0.0f32, 0.0f32);
    for base in [110.0f32, 329.63] {
        for c in (-50..=50).step_by(10) {
            let f = base * 2f32.powf(c as f32 / 1200.0);
            let o = le(&mut inst(&ORIG, 64), f, 64);
            let l = le(&mut inst(&LEVE, 64), f, 64);
            let (eo, el) = (o.map(|r| r.1), l.map(|r| r.1));
            println!("{base:7.2} | {c:+4} | {} | {}", eo.map(|v| format!("{v:+.2}")).unwrap_or("sem leitura".into()), el.map(|v| format!("{v:+.2}")).unwrap_or("sem leitura".into()));
            pior_o = pior_o.max(eo.unwrap_or(99.0).abs());
            pior_l = pior_l.max(el.unwrap_or(99.0).abs());
        }
    }
    println!("pior erro: original {pior_o:.2} cents, leve {pior_l:.2} cents");
    assert!(pior_l < 3.0, "erro do leve acima de 3 cents");
}

/// Tempo de resposta: (a) do inicio da nota depois de silencio ate a primeira leitura dentro de 5 cents; (b) da troca de nota (110 -> 196 Hz)
/// ate a leitura nova dentro de 5 cents. Consulta a leitura a cada bloco de 64 amostras (1,33 ms).
#[test]
fn tempo_de_resposta_leve_x_original() {
    fn resposta(p: &mut Instance, antes: &[f32], depois: &[f32], f_alvo: f32) -> Option<f32> {
        let mut y = vec![0.0f32; 64];
        for c in antes.chunks(64) {
            p.process(c, &mut y[..c.len()]).unwrap();
        }
        let mut t = 0usize;
        for c in depois.chunks(64) {
            p.process(c, &mut y[..c.len()]).unwrap();
            t += c.len();
            let lida = p.param(2).unwrap();
            if lida > 0.0 && (1200.0 * (lida / f_alvo).log2()).abs() < 5.0 {
                return Some(t as f32 * 1000.0 / TAXA);
            }
        }
        None
    }
    let silencio = vec![0.0f32; 24000];
    println!("caso | original (ms) | leve (ms)");
    let mut ms = vec![];
    for (nome, antes, f) in [("inicio apos silencio, 110 Hz", silencio.clone(), 110.0f32), ("inicio apos silencio, 440 Hz", silencio.clone(), 440.0), ("troca 110 -> 196 Hz", tom(110.0, 24000), 196.0)] {
        let depois = tom(f, 24000);
        let o = resposta(&mut inst(&ORIG, 64), &antes, &depois, f);
        let l = resposta(&mut inst(&LEVE, 64), &antes, &depois, f);
        let fmt = |v: Option<f32>| v.map(|x| format!("{x:7.1}")).unwrap_or("sem leitura".into());
        println!("{nome} | {} | {}", fmt(o), fmt(l));
        ms.push((o, l));
    }
    for (o, l) in ms {
        assert!(l.is_some() && o.is_some());
        assert!(l.unwrap() <= o.unwrap() * 1.5 + 10.0, "leve bem mais lento que o original: {o:?} {l:?}");
    }
}
