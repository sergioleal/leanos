//! Prefixo de hora para todo log que vai à tela (regra do usuário, 2026-12-11): `hh:mm:ss` = tempo desde o boot (uptime),
//! o mesmo formato do `testes`. Use `ulib::logln!(...)` em vez de `println!` nas linhas de STATUS (progresso, OK/FALHA/INFO, RESULTADO,
//! ab-boot, retorno). Saída interativa de comando (ls, cat, o eco do que o usuário digita) e texto de uso/ajuda NÃO levam prefixo.
use core::fmt;

/// `hh:mm:ss` do uptime (horas passam de 99 sem cortar).
pub struct Stamp;

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = crate::uptime_ms() / 1000;
        write!(f, "{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}

/// Como `println!`, com `hh:mm:ss ` na frente (só a primeira linha, se a mensagem tiver várias).
#[macro_export]
macro_rules! logln {
    ($($arg:tt)*) => ($crate::println!("{} {}", $crate::log::Stamp, format_args!($($arg)*)));
}
