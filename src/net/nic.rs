//! Placa de rede: o que o kernel precisa de um driver. Cada placa (virtio-net no QEMU, no futuro a
//! Ethernet do RP1 no Pi 500 e adaptadores USB) implementa `Nic`; `probe` acha a primeira que existir.

use alloc::boxed::Box;

/// Uma placa Ethernet. Os quadros são Ethernet crus, sem o FCS.
pub trait Nic: Send {
    fn name(&self) -> &'static str;
    fn mac(&self) -> [u8; 6];
    /// Copia o próximo quadro recebido para `buf`; `None` se não há nenhum.
    fn recv(&mut self, buf: &mut [u8]) -> Option<usize>;
    /// Transmite um quadro. Retorna false se a placa não pôde aceitar (fila cheia).
    fn send(&mut self, frame: &[u8]) -> bool;
}

/// Procura uma placa de rede entre os drivers compilados nesta placa-alvo.
pub fn probe() -> Option<Box<dyn Nic>> {
    #[cfg(feature = "board_virt")]
    if let Some(n) = super::virtio::probe() {
        return Some(Box::new(n));
    }
    None
}
