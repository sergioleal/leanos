//! Armazenamento do LeanOS (veja docs/STORE.md).
//!
//! * [`pkg`]: pacote SOMENTE LEITURA (amps, IRs, ícones, presets de fábrica), lido sem alocar.
//! * [`log`]: log append-only com CRC, A/B, para presets/estado do usuário.
//! * [`region`]: onde cada coisa fica na região crua do cartão (LBA em `u64`: cartões de 2 TB).
//! * [`show`]: formato compacto de board e setlist (o que o LeanOS usa do VSTBoard).
//! * [`vstboard`]: importador da pasta de dados/show do VSTBoard (ferramenta do PC).
//! * [`exfat`]: driver exFAT (partição de DADOS do cartão: arquivos e pastas, até 2 TB).
//! * [`block`]: o trait de dispositivo de blocos de 512 B.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod block;
pub mod crc;
#[cfg(feature = "alloc")]
pub mod exfat;
#[cfg(feature = "alloc")]
pub mod log;
pub mod pkg;
#[cfg(feature = "alloc")]
pub mod show;
#[cfg(feature = "vstboard")]
pub mod vstboard;
#[cfg(feature = "alloc")]
pub mod region;

/// Erros do armazenamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Falha do dispositivo de blocos.
    Io,
    /// Magic ou versão desconhecidos.
    Formato,
    /// CRC não confere.
    Crc,
    /// Campo fora dos limites (arquivo truncado ou corrompido).
    Limites,
    /// Sem espaço (mesmo depois de compactar).
    Cheio,
    /// Chave/valor grande demais ou argumento inválido.
    Argumento,
}
