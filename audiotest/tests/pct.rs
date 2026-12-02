//! Percentis da medida dentro da thread de audio: exatos, do MESMO conjunto, sempre coerentes (p50 <= p99 <= p99,9 <= max).
//! Reproduz o defeito achado nos soaks #0082/#0074 (p99 maior que p99,9 e que o maximo, por reportar o meio de um bin de 25 us).

use audiotest::usb_audio::{hist_percentile, percentiles_coherent};

/// Gerador deterministico (nao ha `rand` aqui).
fn lcg(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed >> 33
}

fn hist_of(values: &[u32], bins: usize) -> Vec<u32> {
    let mut h = vec![0u32; bins];
    for &v in values {
        h[(v as usize).min(bins - 1)] += 1;
    }
    h
}

/// A definicao por ordenacao: o ceil(n * pm / 1000)-esimo menor valor.
fn exact(values: &[u32], pm: u32) -> u32 {
    let mut s = values.to_vec();
    s.sort_unstable();
    let rank = ((s.len() as u64 * pm as u64 + 999) / 1000).max(1) as usize;
    s[rank - 1]
}

#[test]
fn percentil_do_histograma_de_1us_e_igual_ao_da_ordenacao() {
    let mut seed = 7u64;
    for n in [1usize, 2, 9, 100, 301, 9002] {
        for base in [1500u32, 1812, 2000] {
            // latencias parecidas com as medidas: base + 0/125 us + ruido de alguns us, com raros valores altos
            let v: Vec<u32> = (0..n)
                .map(|_| {
                    let r = lcg(&mut seed);
                    base + if r % 2 == 0 { 0 } else { 125 } + (r % 7) as u32 + if r % 997 == 0 { 800 } else { 0 }
                })
                .collect();
            let h = hist_of(&v, 8192);
            for pm in [500u32, 990, 999] {
                assert_eq!(hist_percentile(8192, |i| h[i], n as u32, pm) as u32, exact(&v, pm), "n {n} base {base} pm {pm}");
            }
        }
    }
}

#[test]
fn p50_p99_p999_max_ficam_sempre_em_ordem() {
    let mut seed = 99u64;
    for _ in 0..200 {
        let n = 1 + (lcg(&mut seed) % 9500) as usize;
        let v: Vec<u32> = (0..n).map(|_| 1400 + (lcg(&mut seed) % 700) as u32).collect();
        let h = hist_of(&v, 8192);
        let max = *v.iter().max().unwrap() as u64;
        let (p50, p99, p999) = (
            hist_percentile(8192, |i| h[i], n as u32, 500) as u64,
            hist_percentile(8192, |i| h[i], n as u32, 990) as u64,
            hist_percentile(8192, |i| h[i], n as u32, 999) as u64,
        );
        assert!(percentiles_coherent(p50, p99, p999, max), "n {n}: {p50} {p99} {p999} {max}");
    }
}

#[test]
fn o_defeito_antigo_era_o_meio_do_bin_de_25us_e_o_teste_o_rejeita() {
    // reproduz: max exato 1876, bin de 25 us [1875, 1900) reportado pelo meio = 1887 > max
    let v: Vec<u32> = vec![1812; 8000].into_iter().chain(vec![1876; 100]).collect();
    let old_p99 = (1876 / 25) * 25 + 12; // 1887: o que o histograma de 25 us devolvia
    assert!(old_p99 > 1876, "o valor antigo ultrapassava o maximo exato");
    assert!(!percentiles_coherent(1812, old_p99 as u64, 1875, 1876), "o resultado antigo e incoerente e tem de ser rejeitado");
    // com bins de 1 us o p99 e exato (e coerente)
    let h = hist_of(&v, 8192);
    let n = v.len() as u32;
    let p99 = hist_percentile(8192, |i| h[i], n, 990) as u64;
    let p999 = hist_percentile(8192, |i| h[i], n, 999) as u64;
    assert!(percentiles_coherent(1812, p99, p999, 1876), "{p99} {p999}");
    assert!(p99 <= 1876);
}

#[test]
fn incoerencia_e_rejeitada() {
    assert!(percentiles_coherent(1687, 1762, 1775, 1776));
    assert!(!percentiles_coherent(1812, 1887, 1875, 1876), "p99 > p99,9");
    assert!(!percentiles_coherent(1812, 1700, 1750, 1760), "p50 > p99");
    assert!(!percentiles_coherent(1000, 1100, 1200, 1150), "p99,9 > max");
}
