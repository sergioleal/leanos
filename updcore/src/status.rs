//! Fase 4 do update: status ANONIMO opcional (docs/UPDATE.md). Desligado por padrao: so sai se `/update.cfg` tiver `report=on`.
//! O que sai e SO isto, num GET `s/<protocolo>/<pacote>/<resultado>`: versao do protocolo, numero do pacote e o resultado
//! (`OK`, `FALHA`, `VOLTOU`, `PARCIAL`). Nada de IP do Pi, MAC, serial, hardware, log, caminhos ou dados do usuario.
use core::fmt::Write;

use crate::BufW;

pub const PROTO: u32 = 1;

pub fn resultado_valido(r: &str) -> bool {
    matches!(r, "OK" | "FALHA" | "VOLTOU" | "PARCIAL")
}

/// `s/1/0177/OK`; `None` se o resultado nao e um dos permitidos.
pub fn caminho<'a>(pacote: u32, res: &str, out: &'a mut [u8]) -> Option<&'a str> {
    if !resultado_valido(res) || pacote > 9999 {
        return None;
    }
    let mut w = BufW::new(out);
    let _ = write!(w, "s/{PROTO}/{pacote:04}/{res}");
    let n = w.n;
    core::str::from_utf8(&out[..n]).ok()
}

/// Lê a linha de `ultimo.txt` (`RESULTADO update: pacote #0177 INSTALADO...`, `VOLTOU: ... pacote #0178 ...`,
/// `FALHA ... pacote #0177 ...`) e devolve (pacote, resultado). So o numero e a classe saem do texto; o resto nunca.
pub fn do_ultimo(linha: &str) -> Option<(u32, &'static str)> {
    let i = linha.find('#')?;
    let dig: u32 = linha[i + 1..].chars().take_while(|c| c.is_ascii_digit()).collect::<heapless_digits::D>().0;
    if !linha[i + 1..].starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let res = if linha.contains("VOLTOU") {
        "VOLTOU"
    } else if linha.contains("FALHA") {
        "FALHA"
    } else if linha.contains("INSTALADO") || linha.contains("baixado e conferido") {
        "OK"
    } else {
        return None;
    };
    Some((dig, res))
}

mod heapless_digits {
    /// Junta digitos num numero sem alocar (`collect` para u32).
    pub struct D(pub u32);
    impl FromIterator<char> for D {
        fn from_iter<I: IntoIterator<Item = char>>(it: I) -> Self {
            let mut n = 0u32;
            for c in it {
                n = n.saturating_mul(10).saturating_add(c as u32 - '0' as u32);
            }
            D(n)
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    #[test]
    fn caminho_so_com_o_minimo() {
        let mut b = [0u8; 40];
        assert_eq!(caminho(177, "OK", &mut b), Some("s/1/0177/OK"));
        assert_eq!(caminho(0, "VOLTOU", &mut b), Some("s/1/0000/VOLTOU"));
        assert_eq!(caminho(177, "ok", &mut b), None);
        assert_eq!(caminho(177, "OK/../x", &mut b), None);
        assert_eq!(caminho(10000, "OK", &mut b), None);
    }

    #[test]
    fn classifica_o_ultimo_resultado() {
        assert_eq!(do_ultimo("RESULTADO update: pacote #0177 INSTALADO no cartao (kernel no slot b, 12 arquivos trocados)"), Some((177, "OK")));
        assert_eq!(do_ultimo("RESULTADO update: pacote #0001 baixado e conferido no staging (o cartao NAO foi alterado)"), Some((1, "OK")));
        assert_eq!(do_ultimo("RESULTADO update: VOLTOU: o kernel do pacote #0178 (slot b) nao confirmou"), Some((178, "VOLTOU")));
        assert_eq!(do_ultimo("FALHA update: ao terminar o pacote #0178: staging incompleto"), Some((178, "FALHA")));
        assert_eq!(do_ultimo("RESULTADO update: algo sem numero"), None);
        assert_eq!(do_ultimo("RESULTADO update: pacote # sem digito INSTALADO"), None);
    }

    #[test]
    fn nada_pessoal_no_caminho() {
        // o caminho e montado so de numero e resultado: nenhum campo livre entra
        let mut b = [0u8; 40];
        let c = caminho(5, "FALHA", &mut b).unwrap();
        assert!(c.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'/'));
    }
}
