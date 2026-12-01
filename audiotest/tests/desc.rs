//! Descritores SINTETICOS (montados a mao): o da Quantum segue o que o `lsusb` dela mostrou (UAC2, clock id 7,
//! saida iface 2 alt 1 com 4 canais e feedback EP 0x85, entrada iface 1 alt 1 com 6 canais EP 0x83). Os outros
//! sao HIPOTESES do que uma interface nova poderia declarar: provam que o diagnostico recusa e diz o motivo, nao que
//! a Scarlett (ou qualquer aparelho real) tenha esses descritores.

use audiotest::usb_audio::{diagnose, find_capture, find_playback, known_device};

fn iface(num: u8, alt: u8, neps: u8, sub: u8, proto: u8) -> Vec<u8> {
    vec![9, 4, num, alt, neps, 1, sub, proto, 0]
}

fn as_general(ch: u8) -> Vec<u8> {
    vec![16, 0x24, 1, 2, 0, 1, 1, 0, 0, 0, ch, 0, 0, 0, 0, 0]
}

fn fmt(subslot: u8, bits: u8) -> Vec<u8> {
    vec![6, 0x24, 2, 1, subslot, bits]
}

fn ep(addr: u8, attr: u8, mps: u16, ival: u8) -> Vec<u8> {
    vec![7, 5, addr, attr, mps as u8, (mps >> 8) as u8, ival]
}

fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}

fn control() -> Vec<u8> {
    // iface 0 alt 0 (controle UAC2) + fonte de clock id 7
    cat(&[iface(0, 0, 0, 1, 0x20), vec![8, 0x24, 0x0A, 7, 3, 0, 0, 0]])
}

fn quantum_like() -> Vec<u8> {
    cat(&[
        control(),
        iface(1, 0, 0, 2, 0x20),
        iface(1, 1, 1, 2, 0x20),
        as_general(6),
        fmt(4, 24),
        ep(0x83, 0x25, 600, 1), // IN isocrono assincrono, dados com feedback implicito
        iface(2, 0, 0, 2, 0x20),
        iface(2, 1, 2, 2, 0x20),
        as_general(4),
        fmt(4, 24),
        ep(0x03, 0x05, 400, 1), // OUT isocrono (assincrono)
        ep(0x85, 0x11, 4, 4),   // IN isocrono de FEEDBACK
    ])
}

#[test]
fn quantum_sintetica_serve_igual_ao_que_funciona() {
    let c = quantum_like();
    let p = find_playback(&c).expect("saida");
    assert_eq!((p.iface, p.alt, p.out_ep, p.fb_ep, p.channels, p.clock), (2, 1, 0x03, 0x85, 4, 7));
    let cap = find_capture(&c).expect("entrada");
    assert_eq!((cap.iface, cap.alt, cap.in_ep, cap.channels), (1, 1, 0x83, 6));
    let d = diagnose(&c);
    assert!(d.iter().filter(|l| l.contains("SERVE")).count() == 2, "{d:#?}");
    assert!(d.iter().any(|l| l.contains("SAIDA usara iface 2 alt 1")));
    assert!(d.iter().any(|l| l.contains("ENTRADA usara iface 1 alt 1")));
}

#[test]
fn saida_sem_feedback_explicito_e_recusada_com_motivo() {
    // Hipotese: saida sem endpoint de feedback (adaptativa ou feedback implicito pela entrada).
    let c = cat(&[
        control(),
        iface(1, 0, 0, 2, 0x20),
        iface(1, 1, 1, 2, 0x20),
        as_general(2),
        fmt(4, 24),
        ep(0x81, 0x25, 300, 1),
        iface(2, 0, 0, 2, 0x20),
        iface(2, 1, 1, 2, 0x20),
        as_general(2),
        fmt(4, 24),
        ep(0x01, 0x05, 300, 1),
    ]);
    assert!(find_playback(&c).is_none());
    assert!(find_capture(&c).is_some());
    let d = diagnose(&c);
    assert!(d.iter().any(|l| l.contains("SAIDA") && l.contains("FEEDBACK explicito")), "{d:#?}");
    assert!(d.iter().any(|l| l.contains("NENHUMA alternativa de SAIDA")));
}

#[test]
fn amostra_de_3_bytes_e_recusada_com_motivo() {
    let c = cat(&[
        control(),
        iface(2, 0, 0, 2, 0x20),
        iface(2, 1, 2, 2, 0x20),
        as_general(2),
        fmt(3, 24),
        ep(0x01, 0x05, 300, 1),
        ep(0x81, 0x11, 4, 4),
    ]);
    assert!(find_playback(&c).is_none());
    let d = diagnose(&c);
    assert!(d.iter().any(|l| l.contains("3 B/24 bits")), "{d:#?}");
}

#[test]
fn uac1_e_recusado_com_motivo() {
    let c = cat(&[
        iface(0, 0, 0, 1, 0),
        iface(1, 0, 0, 2, 0),
        iface(1, 1, 1, 2, 0),
        vec![8, 0x24, 2, 1, 2, 2, 16, 1], // UAC1 FORMAT_TYPE_I: 2 canais, 2 B, 16 bits
        ep(0x01, 0x09, 192, 1),
    ]);
    assert!(find_playback(&c).is_none());
    let d = diagnose(&c);
    assert!(d.iter().any(|l| l.contains("UAC1") && l.contains("so aceito UAC2")), "{d:#?}");
}

#[test]
fn dispositivo_sem_streaming_e_dito() {
    let c = control();
    let d = diagnose(&c);
    assert_eq!(d.len(), 1);
    assert!(d[0].contains("nenhuma interface de streaming"));
}

#[test]
fn tabela_de_aparelhos() {
    assert!(known_device(0x194f, 0x0609).unwrap().contains("Quantum"));
    assert!(known_device(0x1235, 0x8211).unwrap().contains("suposto"));
    assert!(known_device(0x1234, 0x0001).is_none());
}
