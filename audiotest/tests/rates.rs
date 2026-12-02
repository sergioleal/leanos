//! Taxas: decodificacao do GET_RANGE do clock (UAC2), taxas padrao aceitas, pedido de taxa e estado do plano.
//! As respostas de GET_RANGE aqui sao SINTETICAS (nao e o que a Quantum respondeu: isso so o Pi mostra).

use audiotest::usb_audio::{fmt_pending, parse_pending, parse_range, range_accepts, requested_rate, std_rates_accepted};

fn range_resp(r: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut v = (r.len() as u16).to_le_bytes().to_vec();
    for &(a, b, c) in r {
        v.extend_from_slice(&a.to_le_bytes());
        v.extend_from_slice(&b.to_le_bytes());
        v.extend_from_slice(&c.to_le_bytes());
    }
    v
}

#[test]
fn faixas_discretas_viram_a_lista_de_taxas() {
    let r = parse_range(&range_resp(&[(44100, 44100, 0), (48000, 48000, 0), (88200, 88200, 0), (96000, 96000, 0), (176400, 176400, 0), (192000, 192000, 0)]));
    assert_eq!(r.len(), 6);
    assert_eq!(std_rates_accepted(&r), vec![44100, 48000, 88200, 96000, 176400, 192000]);
}

#[test]
fn faixa_continua_com_passo_aceita_so_os_multiplos() {
    let r = parse_range(&range_resp(&[(8000, 96000, 8000)]));
    assert!(range_accepts(&r, 48000) && range_accepts(&r, 96000) && range_accepts(&r, 16000));
    assert!(!range_accepts(&r, 44100), "44100 nao e multiplo de 8000 a partir de 8000");
    assert!(!range_accepts(&r, 192000));
    assert_eq!(std_rates_accepted(&r), vec![8000, 16000, 32000, 48000, 96000]);
}

#[test]
fn resposta_truncada_ou_vazia_nao_quebra() {
    assert!(parse_range(&[]).is_empty());
    assert!(parse_range(&[0, 0]).is_empty());
    // diz 3 faixas mas so traz uma
    let mut b = range_resp(&[(48000, 48000, 0)]);
    b[0] = 3;
    assert_eq!(parse_range(&b).len(), 1);
}

#[test]
fn taxa_pedida_no_audio_cfg() {
    assert_eq!(requested_rate("rate=96000\n"), Some(96000));
    assert_eq!(requested_rate("# comentario\n\n rate=44100 \n"), Some(44100));
    assert_eq!(requested_rate("nada\n"), None);
    assert_eq!(requested_rate("rate=abc\n"), None);
}

#[test]
fn estado_das_taxas_pendentes_vai_e_volta() {
    let v = vec![44100u32, 48000, 96000];
    assert_eq!(parse_pending(&fmt_pending(&v)), v);
    assert!(parse_pending("").is_empty());
    assert!(parse_pending(&fmt_pending(&[])).is_empty());
}
