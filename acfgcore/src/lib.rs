//! Logica pura do AutoCfg do bloco 1 (plano congelado em `lab/docs/PLANO_AUTOCFG_BLOCO1.md`, aprovado pelo usuario em 2026-12-12).
//! `no_std` + `alloc`, sem E/S: o `autoconf` mede e chama estas funcoes para decidir; os testes rodam no PC.
//!
//! Decisoes do usuario aplicadas aqui: validade = 0 perdas, 0 underruns, 0 erros de transporte, 0 blocos tardios, integridade;
//! 125 us = referencia de diferenca relevante (patamar USB), nao resolucao; a escolha NAO usa o clique do loopback (so a
//! estimativa de operacao: transporte calibrado da taxa + latencia declarada da cadeia + atraso declarado do reamostrador);
//! 1 repeticao registrada por passada de validacao (2 falhas seguidas = nao validada); V1 de `threads 2`: nucleos distintos em
//! >= 99 % dos blocos e nenhuma thread no nucleo 3.
#![no_std]

extern crate alloc;
use alloc::{format, string::String, vec::Vec};

/// Diferenca relevante inicial (us): 1 patamar USB. Referencia, nao resolucao absoluta da medida.
pub const REF_RELEVANTE_US: f64 = 125.0;
/// V1: fracao minima dos blocos com as 2 threads em nucleos distintos.
pub const V1_DISTINTOS_MIN: f64 = 0.99;
/// Alvos de tempo de calibracao (HA6): por cenario e por boot (segundos).
pub const ALVO_CENARIO_S: u64 = 600;
pub const ALVO_BOOT_S: u64 = 1800;
/// Atraso declarado do reamostrador do host (taxa_dsp 48000 q2) por taxa de transporte, em us (docs/MULTITAXA.md); 48 kHz = sem reamostrar.
pub fn atraso_reamostrador_us(hz: u32) -> f64 {
    match hz {
        96000 => 72.9,
        192000 => 88.5,
        _ => 0.0,
    }
}

// ------------------------------------------------------------------ cenarios e candidatas
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cenario {
    A,
    B,
    D,
    F,
    G,
}
impl Cenario {
    pub fn de_texto(t: &str) -> Option<Cenario> {
        match t {
            "A" => Some(Cenario::A),
            "B" => Some(Cenario::B),
            "D" => Some(Cenario::D),
            "F" => Some(Cenario::F),
            "G" => Some(Cenario::G),
            _ => None,
        }
    }
    pub fn nome(self) -> &'static str {
        match self {
            Cenario::A => "A",
            Cenario::B => "B",
            Cenario::D => "D",
            Cenario::F => "F",
            Cenario::G => "G",
        }
    }
    /// Celula (pasta do pacote lbpk); `None` = sem pacote (cadeia vazia, D0).
    pub fn celula(self) -> Option<&'static str> {
        match self {
            Cenario::A => None,
            Cenario::B => Some("fn"),
            Cenario::D => Some("fl1"),
            Cenario::F => Some("fp2x1"),
            Cenario::G => Some("fp4x1"),
        }
    }
    /// Ramos independentes (`threads` so e variavel com >= 2).
    pub fn ramos(self) -> u32 {
        match self {
            Cenario::F => 2,
            Cenario::G => 4,
            _ => 1,
        }
    }
}

/// Uma candidata: taxa de transporte, modo (S2 = bloco variavel) e `threads` (1 ou 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cand {
    pub hz: u32,
    pub s2: bool,
    pub threads: u8,
}
impl Cand {
    pub fn nome(&self) -> String {
        format!("{}k-{}-t{}", self.hz / 1000, if self.s2 { "S2" } else { "S1" }, self.threads)
    }
    /// Quanto menor, mais simples (desempate): S1 antes de S2, 1 thread antes de 2, 48 kHz (sem reamostrar) antes de 96 e 192.
    pub fn complexidade(&self) -> u32 {
        (if self.s2 { 8 } else { 0 }) + (if self.threads >= 2 { 4 } else { 0 }) + match self.hz { 48000 => 0, 96000 => 1, _ => 2 }
    }
}

/// Candidatas por cenario, com a poda por evidencia do plano (secao 2): 16 no total.
pub fn candidatas(c: Cenario) -> Vec<Cand> {
    let k = |hz, s2, threads| Cand { hz, s2, threads };
    match c {
        Cenario::A => alloc::vec![k(96000, false, 1), k(96000, true, 1), k(48000, false, 1)],
        Cenario::B | Cenario::D => alloc::vec![k(96000, false, 1), k(48000, false, 1)],
        Cenario::F => alloc::vec![k(96000, false, 1), k(96000, false, 2), k(192000, false, 1), k(192000, false, 2), k(48000, false, 1)],
        Cenario::G => alloc::vec![k(96000, false, 2), k(192000, false, 2), k(48000, false, 2), k(96000, false, 1)],
    }
}

// ------------------------------------------------------------------ medida e validade
/// Resumo de uma candidata medida (uma ou mais passadas). Unidades: us; contagens em blocos/quadros.
#[derive(Clone, Debug, Default)]
pub struct Medida {
    pub passadas: u32,
    /// passadas com integridade do rig (sequencia, bit a bit, sem retorno 0, contadores por pacote)
    pub integras: u32,
    pub perdas: i64,
    pub underruns: i64,
    pub erros: i64,
    /// blocos acima da janela (`violacoes` do rig); prazo efetivo cumprido = 0
    pub tardios: i64,
    /// pulos LATE_JUMPS do kernel na chamada (-1 = nao lido)
    pub late_jumps: i64,
    pub custo_med_us: f64,
    pub custo_p999_us: f64,
    /// round trip processado medido (p50, us; 0 = nao lido): NAO entra na escolha, so em HA5 e na classe
    pub rt_p50_us: i64,
}

/// Motivos de invalidade (vazio = valida). Criterio final do usuario: tudo zero e 100 % das passadas integras.
pub fn motivos_invalida(m: &Medida) -> Vec<String> {
    let mut v = Vec::new();
    if m.passadas == 0 {
        v.push(String::from("sem passadas"));
    }
    if m.integras < m.passadas {
        v.push(format!("integridade: {} de {} passadas", m.integras, m.passadas));
    }
    if m.perdas != 0 {
        v.push(format!("perdas {}", m.perdas));
    }
    if m.underruns != 0 {
        v.push(format!("underruns {}", m.underruns));
    }
    if m.erros != 0 {
        v.push(format!("erros de transporte {}", m.erros));
    }
    if m.tardios != 0 {
        v.push(format!("blocos tardios {}", m.tardios));
    }
    if m.late_jumps > 0 {
        v.push(format!("pulos do kernel (LATE_JUMPS) {}", m.late_jumps));
    }
    v
}
pub fn valida(m: &Medida) -> bool {
    motivos_invalida(m).is_empty()
}
/// Indicador auxiliar de margem (NAO e criterio): p99,9 do custo por bloco / janela (125 us por microquadro).
pub fn indicador_margem(custo_p999_us: f64, janela_us: f64) -> f64 {
    if janela_us > 0.0 { custo_p999_us / janela_us } else { f64::NAN }
}

// ------------------------------------------------------------------ FALHA classificada (E2)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Falha {
    Nenhuma,
    /// perdas, underruns ou erros de transporte (dado efetivo)
    Perda,
    /// blocos tardios sem perda
    Tardio,
    /// passada em regime (>= 20 % dos cliques com RT > 3000 us), sem perda
    Regime,
    /// falha do detector do clique (sem retorno ou poucos cliques), sem perda
    Detector,
    /// integridade (sequencia/bit a bit) sem perda declarada
    Integridade,
}
impl Falha {
    pub fn nome(self) -> &'static str {
        match self {
            Falha::Nenhuma => "nenhuma",
            Falha::Perda => "perda",
            Falha::Tardio => "tardio",
            Falha::Regime => "regime",
            Falha::Detector => "detector",
            Falha::Integridade => "integridade",
        }
    }
}
/// Classifica uma passada (ordem: perda > tardio > regime > detector > integridade).
pub fn classifica_falha(perdas: i64, underruns: i64, erros: i64, tardios: i64, cliques: i64, cliques_longos: i64, sem_ret: i64, integra: bool) -> Falha {
    if perdas != 0 || underruns != 0 || erros != 0 {
        Falha::Perda
    } else if tardios != 0 {
        Falha::Tardio
    } else if cliques > 0 && cliques_longos * 5 >= cliques {
        Falha::Regime
    } else if sem_ret != 0 || cliques < 5 {
        Falha::Detector
    } else if !integra {
        Falha::Integridade
    } else {
        Falha::Nenhuma
    }
}

// ------------------------------------------------------------------ regra da repeticao (decisao 1 do usuario)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passada {
    /// a 1a passada passou
    Validada,
    /// a 1a falhou: repetir 1 vez (as duas ficam registradas)
    Repetir,
    /// a repeticao passou
    ValidadaComRepeticao,
    /// 2 falhas seguidas
    NaoValidada,
}
/// `primeira` = a 1a passada passou; `repeticao` = resultado da repeticao (None = ainda nao feita).
pub fn regra_repeticao(primeira: bool, repeticao: Option<bool>) -> Passada {
    match (primeira, repeticao) {
        (true, _) => Passada::Validada,
        (false, None) => Passada::Repetir,
        (false, Some(true)) => Passada::ValidadaComRepeticao,
        (false, Some(false)) => Passada::NaoValidada,
    }
}
/// A validacao exige que TODAS as passadas fiquem validadas (com no maximo 1 repeticao cada).
pub fn validacao_ok(passadas: &[Passada]) -> bool {
    !passadas.is_empty() && passadas.iter().all(|p| matches!(p, Passada::Validada | Passada::ValidadaComRepeticao))
}

// ------------------------------------------------------------------ latencia estimada e selecao
/// Estimativa de latencia efetiva em operacao (us), SEM clique da cadeia: transporte calibrado da taxa (D0) + latencia declarada da
/// cadeia (amostras na taxa da cadeia -> us) + atraso declarado do reamostrador. `lat_decl_am < 0` (rig nao informou) = 0.
pub fn latencia_estimada_us(transporte_us: f64, lat_decl_am: i64, taxa_cadeia_hz: u32, hz: u32) -> f64 {
    let decl = if lat_decl_am > 0 && taxa_cadeia_hz > 0 { lat_decl_am as f64 * 1e6 / taxa_cadeia_hz as f64 } else { 0.0 };
    transporte_us + decl + atraso_reamostrador_us(hz)
}

/// Candidata avaliada: medida + estimativa.
#[derive(Clone, Debug)]
pub struct Av {
    pub cand: Cand,
    pub m: Medida,
    pub est_us: f64,
}

/// Ordem de preferencia entre as candidatas VALIDAS (indices em `avs`). Primeiro as que ficam a menos de 125 us da melhor estimativa
/// (equivalentes na escolha): entre elas simplicidade, margem (p99,9 menor), custo medio menor; depois as demais por estimativa.
pub fn ordena(avs: &[Av]) -> Vec<usize> {
    let ok: Vec<usize> = (0..avs.len()).filter(|&i| valida(&avs[i].m)).collect();
    let Some(min) = ok.iter().map(|&i| avs[i].est_us).fold(None, |a: Option<f64>, x| Some(a.map_or(x, |y| y.min(x)))) else { return Vec::new() };
    let (mut grupo, mut resto): (Vec<usize>, Vec<usize>) = ok.into_iter().partition(|&i| avs[i].est_us - min < REF_RELEVANTE_US);
    grupo.sort_by(|&a, &b| {
        let (x, y) = (&avs[a], &avs[b]);
        x.cand.complexidade().cmp(&y.cand.complexidade())
            .then(x.m.custo_p999_us.partial_cmp(&y.m.custo_p999_us).unwrap_or(core::cmp::Ordering::Equal))
            .then(x.m.custo_med_us.partial_cmp(&y.m.custo_med_us).unwrap_or(core::cmp::Ordering::Equal))
            .then(x.est_us.partial_cmp(&y.est_us).unwrap_or(core::cmp::Ordering::Equal))
    });
    resto.sort_by(|&a, &b| avs[a].est_us.partial_cmp(&avs[b].est_us).unwrap_or(core::cmp::Ordering::Equal));
    grupo.extend(resto);
    grupo
}

// ------------------------------------------------------------------ classes da decisao
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Classe {
    Otima,
    Equivalente,
    Aceitavel,
    Conservadora,
    Insegura,
    Inconclusiva,
}
impl Classe {
    pub fn nome(self) -> &'static str {
        match self {
            Classe::Otima => "Otima",
            Classe::Equivalente => "Equivalente",
            Classe::Aceitavel => "Aceitavel",
            Classe::Conservadora => "Conservadora",
            Classe::Insegura => "Insegura",
            Classe::Inconclusiva => "Inconclusiva",
        }
    }
}
/// Uma configuracao comparada (media dos boots da latencia processada medida, desvio entre boots, validade nos boots).
#[derive(Clone, Debug)]
pub struct Alt {
    pub nome: String,
    pub valida: bool,
    pub lat_media_us: f64,
    pub desvio_us: f64,
}
/// Classe da escolhida frente as alternativas medidas no mesmo conjunto de boots (plano, secao 7). `boots_validos` = boots em que a
/// escolhida validou. Menos de 3 boots, ou nenhuma alternativa valida comparavel => Inconclusiva (a menos que a escolhida seja Insegura).
pub fn classe(esc: &Alt, outras: &[Alt], boots_validos: u32) -> Classe {
    if !esc.valida {
        return Classe::Insegura;
    }
    if boots_validos < 3 {
        return Classe::Inconclusiva;
    }
    let Some(melhor) = outras.iter().filter(|a| a.valida).map(|a| a.lat_media_us).fold(None, |a: Option<f64>, x| Some(a.map_or(x, |y| y.min(x)))) else {
        return Classe::Inconclusiva;
    };
    let dif = esc.lat_media_us - melhor;
    if dif <= 0.0 {
        Classe::Otima
    } else if dif <= esc.desvio_us && dif < REF_RELEVANTE_US {
        Classe::Equivalente
    } else if dif <= REF_RELEVANTE_US {
        Classe::Aceitavel
    } else {
        Classe::Conservadora
    }
}

// ------------------------------------------------------------------ V1: `threads 2` em nucleos distintos
#[derive(Clone, Debug, PartialEq)]
pub struct V1 {
    pub blocos: u64,
    pub principal: [u64; 4],
    pub auxiliar: [u64; 4],
    pub mesmo_nucleo: u64,
}
impl V1 {
    pub fn fracao_distintos(&self) -> f64 {
        if self.blocos == 0 { 0.0 } else { 1.0 - self.mesmo_nucleo as f64 / self.blocos as f64 }
    }
    /// V1 cumprida: >= 99 % dos blocos em nucleos distintos e nenhuma thread no nucleo 3 (o do IO USB).
    pub fn ok(&self) -> bool {
        self.blocos > 0 && self.fracao_distintos() >= V1_DISTINTOS_MIN && self.principal[3] == 0 && self.auxiliar[3] == 0
    }
}
fn quatro(s: &str) -> Option<[u64; 4]> {
    let mut it = s.trim().split('/');
    let mut r = [0u64; 4];
    for x in r.iter_mut() {
        *x = it.next()?.trim().parse().ok()?;
    }
    if it.next().is_some() { None } else { Some(r) }
}
/// Le a linha do rig: `2 threads (fork-join, sem pipeline): N blocos; nucleo da principal c0/c1/c2/c3 = a/b/c/d; da auxiliar = a/b/c/d; as 2 no mesmo nucleo em K blocos`
/// (com ou sem o prefixo `INFO vivo_threads:`).
pub fn parse_threads(linha: &str) -> Option<V1> {
    let i = linha.find("2 threads (fork-join")?;
    let l = &linha[i..];
    let blocos: u64 = l.split("): ").nth(1)?.split_whitespace().next()?.parse().ok()?;
    let principal = quatro(l.split("c0/c1/c2/c3 = ").nth(1)?.split(';').next()?)?;
    let auxiliar = quatro(l.split("da auxiliar = ").nth(1)?.split(';').next()?)?;
    let mesmo: u64 = l.split("no mesmo nucleo em ").nth(1)?.split_whitespace().next()?.parse().ok()?;
    Some(V1 { blocos, principal, auxiliar, mesmo_nucleo: mesmo })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boa() -> Medida {
        Medida { passadas: 2, integras: 2, late_jumps: 0, custo_med_us: 21.0, custo_p999_us: 61.0, ..Default::default() }
    }

    #[test]
    fn candidatas_sao_16_e_podadas() {
        let n: usize = [Cenario::A, Cenario::B, Cenario::D, Cenario::F, Cenario::G].iter().map(|&c| candidatas(c).len()).sum();
        assert_eq!(n, 16);
        // S2 so em A; guarda nao e candidata; threads 2 so onde ha >= 2 ramos; 192 kHz so em F e G
        for c in [Cenario::A, Cenario::B, Cenario::D, Cenario::F, Cenario::G] {
            for k in candidatas(c) {
                assert!(!k.s2 || c == Cenario::A, "S2 fora de A: {c:?}");
                assert!(k.threads == 1 || c.ramos() >= 2, "threads 2 sem ramos: {c:?}");
                assert!(k.hz != 192000 || c.ramos() >= 2, "192 kHz fora de F/G: {c:?}");
            }
        }
        assert_eq!(candidatas(Cenario::F).len(), 5);
        assert_eq!(candidatas(Cenario::G).len(), 4);
    }

    #[test]
    fn validade_exige_tudo_zero() {
        assert!(valida(&boa()));
        for f in [
            |m: &mut Medida| m.tardios = 1,
            |m: &mut Medida| m.perdas = 1,
            |m: &mut Medida| m.underruns = 1,
            |m: &mut Medida| m.erros = 1,
            |m: &mut Medida| m.integras = 1,
            |m: &mut Medida| m.late_jumps = 3,
            |m: &mut Medida| m.passadas = 0,
        ] {
            let mut m = boa();
            f(&mut m);
            assert!(!valida(&m), "{:?}", motivos_invalida(&m));
        }
        // late_jumps desconhecido (-1) nao reprova
        let mut m = boa();
        m.late_jumps = -1;
        assert!(valida(&m));
        // G1 do #0239 (p99,9 124,5 us, 29 tardios) fica insegura; p99,9 alto SEM tardios nao reprova (so indicador)
        let mut g1 = boa();
        g1.tardios = 29;
        g1.custo_p999_us = 124.5;
        assert!(!valida(&g1));
        let mut alto = boa();
        alto.custo_p999_us = 124.0;
        assert!(valida(&alto));
        assert!((indicador_margem(118.75, 125.0) - 0.95).abs() < 1e-9);
    }

    #[test]
    fn repeticao_uma_vez() {
        assert_eq!(regra_repeticao(true, None), Passada::Validada);
        assert_eq!(regra_repeticao(false, None), Passada::Repetir);
        assert_eq!(regra_repeticao(false, Some(true)), Passada::ValidadaComRepeticao);
        assert_eq!(regra_repeticao(false, Some(false)), Passada::NaoValidada);
        assert!(validacao_ok(&[Passada::Validada, Passada::ValidadaComRepeticao]));
        assert!(!validacao_ok(&[Passada::Validada, Passada::NaoValidada]));
        assert!(!validacao_ok(&[Passada::Validada, Passada::Repetir]));
        assert!(!validacao_ok(&[]));
    }

    #[test]
    fn falha_classificada() {
        assert_eq!(classifica_falha(873, 0, 0, 0, 147, 103, 0, false), Falha::Perda); // #0257 C: perda efetiva (e regime)
        assert_eq!(classifica_falha(0, 0, 0, 29, 147, 0, 0, true), Falha::Tardio);
        assert_eq!(classifica_falha(0, 0, 0, 0, 147, 75, 0, true), Falha::Regime); // #0256: 75/147 cliques ~8,6 ms
        assert_eq!(classifica_falha(0, 0, 0, 0, 147, 0, 2, false), Falha::Detector);
        assert_eq!(classifica_falha(0, 0, 0, 0, 3, 0, 0, false), Falha::Detector);
        assert_eq!(classifica_falha(0, 0, 0, 0, 147, 0, 0, false), Falha::Integridade);
        assert_eq!(classifica_falha(0, 0, 0, 0, 147, 0, 0, true), Falha::Nenhuma);
    }

    #[test]
    fn latencia_estimada_sem_clique() {
        // transporte 1 500 us, cadeia 0 amostras, 96 kHz: + 72,9
        assert!((latencia_estimada_us(1500.0, 0, 48000, 96000) - 1572.9).abs() < 1e-9);
        // 192 kHz: + 88,5; 48 kHz: sem reamostrar
        assert!((latencia_estimada_us(1500.0, -1, 48000, 192000) - 1588.5).abs() < 1e-9);
        assert!((latencia_estimada_us(1500.0, 0, 48000, 48000) - 1500.0).abs() < 1e-9);
        // 48 amostras a 48 kHz = 1 000 us
        assert!((latencia_estimada_us(0.0, 48, 48000, 48000) - 1000.0).abs() < 1e-9);
    }

    fn av(hz: u32, t: u8, est: f64, p999: f64, valida: bool) -> Av {
        let mut m = boa();
        m.custo_p999_us = p999;
        if !valida {
            m.tardios = 5;
        }
        Av { cand: Cand { hz, s2: false, threads: t }, m, est_us: est }
    }

    #[test]
    fn selecao_pula_invalidas_e_desempata() {
        // a mais rapida e invalida: nunca escolhida
        let avs = [av(96000, 1, 1400.0, 61.0, false), av(48000, 1, 1600.0, 40.0, true), av(96000, 2, 1650.0, 30.0, true)];
        let o = ordena(&avs);
        assert_eq!(o[0], 1);
        // dentro de 125 us da melhor valida: pesa a simplicidade (48 kHz t1 antes de 96 kHz t2), nao o p99,9
        assert_eq!(o, alloc::vec![1, 2]);
        // diferenca >= 125 us: a mais rapida vence, mesmo mais complexa
        let avs = [av(48000, 1, 1800.0, 40.0, true), av(96000, 1, 1600.0, 40.0, true)];
        assert_eq!(ordena(&avs)[0], 1);
        // empate de estimativa e complexidade: menor p99,9
        let avs = [av(96000, 1, 1600.0, 70.0, true), av(96000, 1, 1600.0, 60.0, true)];
        assert_eq!(ordena(&avs)[0], 1);
        // nenhuma valida: vazio (nao decidido)
        assert!(ordena(&[av(96000, 1, 1600.0, 70.0, false)]).is_empty());
    }

    fn alt(n: &str, v: bool, l: f64, d: f64) -> Alt {
        Alt { nome: String::from(n), valida: v, lat_media_us: l, desvio_us: d }
    }

    #[test]
    fn classes() {
        let o = [alt("x", true, 1500.0, 20.0), alt("y", false, 1000.0, 10.0)];
        assert_eq!(classe(&alt("e", true, 1500.0, 20.0), &o, 3), Classe::Otima); // a invalida nao conta
        assert_eq!(classe(&alt("e", true, 1515.0, 20.0), &o, 3), Classe::Equivalente);
        assert_eq!(classe(&alt("e", true, 1560.0, 20.0), &o, 3), Classe::Aceitavel);
        assert_eq!(classe(&alt("e", true, 1625.0, 20.0), &o, 3), Classe::Aceitavel); // exatamente 125 us
        assert_eq!(classe(&alt("e", true, 1700.0, 20.0), &o, 3), Classe::Conservadora);
        assert_eq!(classe(&alt("e", false, 1500.0, 20.0), &o, 3), Classe::Insegura);
        assert_eq!(classe(&alt("e", true, 1500.0, 20.0), &o, 2), Classe::Inconclusiva);
        assert_eq!(classe(&alt("e", true, 1500.0, 20.0), &[], 3), Classe::Inconclusiva);
        assert_eq!(classe(&alt("e", true, 1500.0, 20.0), &[alt("y", false, 1.0, 1.0)], 3), Classe::Inconclusiva);
    }

    #[test]
    fn v1_le_a_linha_do_rig() {
        let l = "INFO vivo_threads: 2 threads (fork-join, sem pipeline): 240000 blocos; nucleo da principal c0/c1/c2/c3 = 120000/120000/0/0; da auxiliar = 0/0/240000/0; as 2 no mesmo nucleo em 0 blocos";
        let v = parse_threads(l).unwrap();
        assert_eq!(v.blocos, 240000);
        assert_eq!(v.principal, [120000, 120000, 0, 0]);
        assert_eq!(v.auxiliar, [0, 0, 240000, 0]);
        assert!(v.ok());
        assert!((v.fracao_distintos() - 1.0).abs() < 1e-12);
        // 2 % no mesmo nucleo: reprova; thread no nucleo 3: reprova
        let mut r = v.clone();
        r.mesmo_nucleo = 4800;
        assert!(!r.ok());
        let mut r = v.clone();
        r.auxiliar = [0, 0, 239000, 1000];
        assert!(!r.ok());
        // exatamente 1 % ainda passa
        let mut r = v.clone();
        r.mesmo_nucleo = 2400;
        assert!(r.ok());
        assert!(parse_threads("INFO outra: nada").is_none());
        assert!(parse_threads("2 threads (fork-join, sem pipeline): x blocos").is_none());
    }
}
