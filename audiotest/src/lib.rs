//! Compila o `usb_audio.rs` do kernel no PC (so o que e puro: descritores e filas) para testar o parser.
extern crate alloc;

/// Substitui `crate::sync::SpinLock` do kernel (no PC um Mutex basta).
pub mod sync {
    pub struct SpinLock<T>(std::sync::Mutex<T>);
    impl<T> SpinLock<T> {
        pub const fn new(v: T) -> Self {
            Self(std::sync::Mutex::new(v))
        }
        pub fn lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
            f(&mut self.0.lock().unwrap())
        }
    }
}

#[path = "../../src/drivers/usb_audio.rs"]
pub mod usb_audio;

/// Substitui `crate::drivers::audio_soak` do kernel (o `usb_audio::owner_gone` desliga o soak): no PC nao ha soak.
pub mod audio_soak {
    pub fn stop() {}
    pub fn set_continuous(_: bool) {}
    pub fn set_align(_: bool) {}
    pub fn set_malha(_: bool) {}
}
