//! Conformidade UAC (docs/UAC.md): descritores SINTETICOS conformes e nao conformes, UAC3 e robustez a descritores
//! malformados. Nada aqui e descritor real de aparelho (so a Quantum/Scarlett no Pi dizem o que declaram).

use audiotest::usb_audio::{describe, diagnose, find_capture, find_playback};

fn iface(num: u8, alt: u8, neps: u8, sub: u8, proto: u8) -> Vec<u8> {
    vec![9, 4, num, alt, neps, 1, sub, proto, 0]
}
fn as_general(ch: u8, fmt_type: u8, formats: u32) -> Vec<u8> {
    let f = formats.to_le_bytes();
    vec![16, 0x24, 1, 2, 0, fmt_type, f[0], f[1], f[2], f[3], ch, 0, 0, 0, 0, 0]
}
fn fmt(subslot: u8, bits: u8) -> Vec<u8> {
    vec![6, 0x24, 2, 1, subslot, bits]
}
fn ep(addr: u8, attr: u8, mps: u16, ival: u8) -> Vec<u8> {
    vec![7, 5, addr, attr, mps as u8, (mps >> 8) as u8, ival]
}
fn clock(id: u8) -> Vec<u8> {
    vec![8, 0x24, 0x0A, id, 3, 7, 0, 0]
}
fn control(clocks: &[Vec<u8>]) -> Vec<u8> {
    let mut v = iface(0, 0, 0, 1, 0x20);
    for c in clocks {
        v.extend_from_slice(c);
    }
    v
}
fn conforme() -> Vec<u8> {
    [
        control(&[clock(7)]),
        iface(1, 0, 0, 2, 0x20),
        iface(1, 1, 1, 2, 0x20),
        as_general(6, 1, 1),
        fmt(4, 24),
        ep(0x83, 0x25, 600, 1),
        iface(2, 0, 0, 2, 0x20),
        iface(2, 1, 2, 2, 0x20),
        as_general(4, 1, 1),
        fmt(4, 24),
        ep(0x03, 0x05, 400, 1),
        ep(0x85, 0x11, 4, 4),
    ]
    .concat()
}

#[test]
fn conforme_serve() {
    let c = conforme();
    assert!(find_playback(&c).is_some() && find_capture(&c).is_some());
}

#[test]
fn formato_nao_pcm_ou_nao_tipo_i_e_recusado() {
    let mut c = conforme();
    // troca o bmFormats da saida (segundo AS_GENERAL) por "so tipo II" (bit 1)
    let i = c.windows(4).rposition(|w| w == [16, 0x24, 1, 2]).unwrap();
    c[i + 6] = 2;
    assert!(find_playback(&c).is_none(), "bmFormats sem PCM nao serve");
    assert!(diagnose(&c).iter().any(|l| l.contains("bmFormats com PCM")));
}

#[test]
fn binterval_diferente_de_1_e_recusado_com_motivo() {
    let mut c = conforme();
    let i = c.windows(3).rposition(|w| w[0] == 7 && w[1] == 5 && w[2] == 0x03).unwrap();
    c[i + 6] = 2;
    assert!(find_playback(&c).is_none());
    assert!(diagnose(&c).iter().any(|l| l.contains("bInterval 2")));
}

#[test]
fn varias_fontes_de_clock_geram_aviso() {
    let mut c = conforme();
    let two = control(&[clock(7), clock(9)]);
    c.splice(0..control(&[clock(7)]).len(), two);
    let d = diagnose(&c);
    assert!(d.iter().any(|l| l.contains("AVISO") && l.contains("2 fonte(s) de clock")), "{d:#?}");
    assert!(find_playback(&c).is_some(), "ainda usa a primeira");
}

#[test]
fn uac3_e_reconhecido_e_recusado_sem_quebrar() {
    // protocolo 0x30 (UAC3): descritores de classe de subtipos que o UAC2 nao conhece
    let c = [
        iface(0, 0, 0, 1, 0x30),
        vec![10, 0x24, 1, 0, 3, 0, 0, 0, 0, 0],
        iface(1, 1, 2, 2, 0x30),
        vec![12, 0x24, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0],
        ep(0x01, 0x05, 300, 1),
        ep(0x81, 0x11, 4, 4),
    ]
    .concat();
    assert!(find_playback(&c).is_none() && find_capture(&c).is_none());
    let desc = describe(&c).join("\n");
    assert!(desc.contains("UAC3 (nao suportado)"), "{desc}");
    assert!(!desc.contains("UAC1"), "UAC3 nao pode ser lido como UAC1: {desc}");
    let d = diagnose(&c);
    assert!(d.iter().any(|l| l.contains("UAC3") && l.contains("so aceito UAC2")), "{d:#?}");
}

#[test]
fn descritores_truncados_ou_corrompidos_nao_dao_panico() {
    let base = conforme();
    // 1) truncado em qualquer tamanho
    for n in 0..=base.len() {
        let c = &base[..n];
        let _ = (describe(c), diagnose(c), find_playback(c), find_capture(c));
    }
    // 2) cada byte trocado por valores de borda
    for i in 0..base.len() {
        for v in [0u8, 1, 2, 3, 0x0A, 0x20, 0x30, 0xFF] {
            let mut c = base.clone();
            c[i] = v;
            let _ = (describe(&c), diagnose(&c), find_playback(&c), find_capture(&c));
        }
    }
}
