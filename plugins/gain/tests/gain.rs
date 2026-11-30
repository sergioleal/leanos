//! Teste do plugin de ganho pela ABI (PC): cargo test --release --target x86_64-pc-windows-msvc
use losp::host::Module;
use losp::{HostApi, ABI_VERSION};
use plg_gain::GainPlugin;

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
static TABLE: losp::PluginTable = losp::table::<GainPlugin>();

#[test]
fn gain_plugin_scales_by_db() {
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    assert_eq!(m.desc.id, "com.leanos.gain");
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x: Vec<f32> = (0..64).map(|i| i as f32 / 64.0 - 0.5).collect();
    let mut y = vec![0.0; 64];
    p.process(&x, &mut y).unwrap();
    assert_eq!(x, y);
    p.set_param(0, 20.0).unwrap();
    p.process(&x, &mut y).unwrap();
    for (a, b) in x.iter().zip(&y) {
        assert!((b - 10.0 * a).abs() < 1e-4);
    }
}
