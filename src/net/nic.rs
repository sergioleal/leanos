//! Placa de rede: o que o kernel precisa de um driver. Cada placa (virtio-net no QEMU, no futuro a
//! Ethernet do RP1 no Pi 500 e adaptadores USB) implementa `Nic`; `probe` acha a primeira que existir.

use alloc::boxed::Box;

/// Uma placa Ethernet. Os quadros são Ethernet crus, sem o FCS.
pub trait Nic: Send {
    fn name(&self) -> &'static str;
    fn mac(&self) -> [u8; 6];
    /// Chamado quando um processo abre a placa: aqui (e só aqui) o driver liga o hardware. Deve
    /// ser rápido (roda com as interrupções desligadas); esperas longas, como a do link, ficam em
    /// `recv`/`send`.
    fn open(&mut self) {}
    /// Texto de diagnóstico (estado do link, contadores, registradores), mostrado em `nic info`.
    fn status(&self) -> alloc::string::String {
        alloc::string::String::new()
    }
    /// Copia o próximo quadro recebido para `buf`; `None` se não há nenhum.
    fn recv(&mut self, buf: &mut [u8]) -> Option<usize>;
    /// Ha quadro esperando? So LEITURA, sem efeito colateral (nao devolve descritor, nao mexe no link). Usado por `net_wait`.
    /// Padrao `true`: um driver que nao sabe dizer faz o `net_wait` voltar na hora (vira um `yield`, comportamento antigo).
    fn rx_pronto(&self) -> bool {
        true
    }
    /// Transmite um quadro. Retorna false se a placa não pôde aceitar (fila cheia).
    fn send(&mut self, frame: &[u8]) -> bool;
}

/// Procura uma placa de rede entre os drivers compilados nesta placa-alvo.
pub fn probe() -> Option<Box<dyn Nic>> {
    #[cfg(feature = "board_virt")]
    if let Some(n) = super::virtio::probe() {
        return Some(Box::new(n));
    }
    // Pi 500: Ethernet do RP1 (só é tocada quando alguém abre a placa; o boot não mexe nela).
    #[cfg(not(any(feature = "board_virt", feature = "board_qemu")))]
    if let Some(n) = super::rp1_gem::probe() {
        return Some(Box::new(n));
    }
    None
}
