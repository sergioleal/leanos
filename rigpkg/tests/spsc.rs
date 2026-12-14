//! Teste de PC da fila PCM SPSC EXPERIMENTAL do kernel (feature `exp_ablacao`, plano de bloqueios, fase 2): o arquivo do kernel e incluido aqui
//! (so usa `core`), e um produtor e um consumidor em threads de verdade conferem ordem, perda e silencio.
include!("../../src/drivers/pcm_spsc.rs");

use std::sync::Arc;

#[test]
fn spsc_uma_thread_volta_do_indice() {
    let q = Spsc::new();
    let (mut prox, mut esp, mut erros) = (0i32, 0i32, 0);
    for volta in 0..5000usize {
        let src: Vec<i32> = (0..2 * (1 + volta % 97)).map(|k| prox + k as i32).collect();
        prox += q.write(&src) as i32;
        let mut dst = vec![-1i32; 2 * (1 + (volta * 7) % 89)];
        let reais = q.take(&mut dst);
        for d in &dst[..reais] {
            erros += (*d != esp) as u32;
            esp += 1;
        }
        assert!(dst[reais..].iter().all(|d| *d == 0), "o que falta vira silencio");
    }
    assert_eq!(erros, 0);
    assert_eq!(q.fill() as i32, prox - esp);
    q.reset();
    assert_eq!(q.fill(), 0);
}

#[test]
fn spsc_duas_threads_sem_perda_e_em_ordem() {
    let q = Arc::new(Spsc::new());
    let total = 2_000_000usize;
    let p = q.clone();
    let prod = std::thread::spawn(move || {
        let mut prox = 0usize;
        while prox < total {
            let n = (2 * (1 + prox % 31)).min(total - prox) / 2 * 2;
            if n == 0 { break; }
            let src: Vec<i32> = (0..n).map(|k| (prox + k) as i32).collect();
            let c = p.write(&src);
            prox += c; // se a fila encheu, tenta de novo com o mesmo prox
            if c == 0 { std::thread::yield_now(); }
        }
    });
    let (mut esp, mut erros) = (0usize, 0usize);
    let mut dst = [0i32; 192];
    while esp < total {
        let reais = q.take(&mut dst);
        for d in &dst[..reais] {
            erros += (*d != esp as i32) as usize;
            esp += 1;
        }
        if reais == 0 { std::thread::yield_now(); }
    }
    prod.join().unwrap();
    assert_eq!(erros, 0, "ordem/valores");
    assert_eq!(esp, total);
}
