//! Drivers de periféricos.

pub mod deck_d6;
pub mod dma;
// Na placa virt não há VideoCore: o caminho do mailbox fica sem uso.
#[cfg_attr(feature = "board_virt", allow(dead_code))]
pub mod framebuffer;
pub mod gic;
#[cfg_attr(feature = "board_virt", allow(dead_code))]
pub mod mailbox;
pub mod pci;
#[cfg(not(any(feature = "board_qemu", feature = "board_virt")))]
pub mod pcie_brcm;
#[cfg(feature = "board_virt")]
pub mod ramfb;
pub mod sdhci;
pub mod uart;
pub mod usb;
pub mod audio_soak;
pub mod usb_audio;
#[cfg(feature = "exp_ablacao")]
pub mod pcm_spsc;
pub mod traco;
pub mod transport_exp;
pub mod usb_hid;
pub mod usb_midi;
pub mod wfe_iso;
pub mod xhci;
