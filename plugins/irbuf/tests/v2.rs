//! Testes do exemplo da ABI v2 (`irbuf`): latencia declarada por instancia, blocos aceitos, saida igual a convolucao direta deslocada pela latencia.
//!   cargo test --release --target x86_64-pc-windows-msvc
use lops::host::{Error, Module};
use lops::{HostApi, ABI_VERSION};
use plg_irbuf::IrBufPlugin;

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
static TABLE: lops::PluginTable = lops::table::<IrBufPlugin>();

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

fn rng(n: usize, mut s: u64, amp: f32) -> Vec<f32> {
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (((s >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0) * amp
        })
        .collect()
}

fn nbi(samples: &[f32]) -> Vec<u8> {
    let mut v = b"NAMI".to_vec();
    v.extend(1u32.to_le_bytes());
    v.extend(48000u32.to_le_bytes());
    v.extend((samples.len() as u32).to_le_bytes());
    for s in samples {
        v.extend(s.to_le_bytes());
    }
    v
}

fn conv(x: &[f32], h: &[f32]) -> Vec<f64> {
    (0..x.len()).map(|i| h.iter().enumerate().filter(|(k, _)| *k <= i).map(|(k, &hk)| hk as f64 * x[i - k] as f64).sum()).collect()
}

fn roda(inst: &mut lops::host::Instance, x: &[f32], bloco: usize) -> Vec<f32> {
    let mut y = vec![0.0f32; x.len()];
    for (a, b) in x.chunks(bloco).zip(y.chunks_mut(bloco)) {
        inst.process(a, b).unwrap();
    }
    y
}

#[test]
fn declara_a_lista_e_recusa_blocos_fora_dela_na_criacao() {
    let m = modulo();
    assert_eq!(m.abi, ABI_VERSION);
    assert_eq!(m.desc.blocks, vec![6, 12, 16, 24, 32, 48, 64, 128]);
    for b in [6u32, 12, 16, 24, 32, 48, 64, 128] {
        assert!(m.instance(&HOST, 48000.0, b).is_ok(), "bloco {b}");
    }
    for b in [1u32, 5, 7, 20, 96, 256] {
        assert!(matches!(m.instance(&HOST, 48000.0, b), Err(Error::BadBlock)), "bloco {b}");
    }
}

#[test]
fn latencia_declarada_depende_do_bloco_da_instancia_e_da_ir() {
    let m = modulo();
    let h = rng(500, 3, 0.1);
    for (bloco, esperado) in [(6u32, 16u32), (12, 16), (24, 16), (48, 0), (16, 0), (32, 0), (64, 0), (128, 0)] {
        let mut i = m.instance(&HOST, 48000.0, bloco).unwrap();
        assert_eq!(i.latency(), 0, "sem IR o plugin e transparente (bloco {bloco})");
        i.load_asset(0, &nbi(&h)).unwrap();
        assert_eq!(i.latency(), esperado, "bloco {bloco}");
    }
}

#[test]
fn saida_e_a_convolucao_direta_atrasada_pela_latencia_declarada() {
    let m = modulo();
    let h = rng(1500, 7, 0.05);
    let x = rng(3072, 9, 0.5);
    let ref_ = conv(&x, &h);
    for bloco in [6usize, 12, 24, 48, 16, 32, 64, 128] {
        let mut i = m.instance(&HOST, 48000.0, bloco as u32).unwrap();
        i.load_asset(0, &nbi(&h)).unwrap();
        let lat = i.latency() as usize;
        let y = roda(&mut i, &x[..x.len() / bloco * bloco], bloco);
        let n = y.len();
        let mut pior = 0.0f64;
        for k in lat..n {
            pior = pior.max((y[k] as f64 - ref_[k - lat]).abs());
        }
        assert!(pior < 2e-4, "bloco {bloco} (latencia {lat}): erro maximo {pior}");
        assert!(y[..lat].iter().all(|v| *v == 0.0), "as primeiras {lat} amostras sao o silencio do buffer");
    }
}

#[test]
fn sala_alinha_o_seco_ao_reverb_com_a_mesma_latencia() {
    let m = modulo();
    let h = rng(800, 11, 0.05);
    let x = rng(1200, 13, 0.4);
    let e: f64 = h.iter().map(|&v| v as f64 * v as f64).sum();
    let hn: Vec<f32> = h.iter().map(|&v| v / e.sqrt() as f32).collect();
    let wet = conv(&x, &hn);
    let mut i = m.instance(&HOST, 48000.0, 24).unwrap();
    i.set_param(0, 1.0).unwrap();
    i.set_param(1, -6.0).unwrap();
    i.load_asset(0, &nbi(&h)).unwrap();
    assert_eq!(i.latency(), 16);
    let y = roda(&mut i, &x, 24);
    let g = 10f64.powf(-6.0 / 20.0);
    let mut pior = 0.0f64;
    for k in 16..y.len() {
        pior = pior.max((y[k] as f64 - (x[k - 16] as f64 + g * wet[k - 16])).abs());
    }
    assert!(pior < 2e-4, "erro maximo {pior}");
}

#[test]
fn reset_zera_o_buffer_interno() {
    let m = modulo();
    let h = rng(300, 5, 0.1);
    let x = rng(240, 6, 0.5);
    let mut i = m.instance(&HOST, 48000.0, 12).unwrap();
    i.load_asset(0, &nbi(&h)).unwrap();
    let a = roda(&mut i, &x, 12);
    i.reset();
    let b = roda(&mut i, &x, 12);
    assert_eq!(a, b, "depois do reset a saida e repetivel");
}
