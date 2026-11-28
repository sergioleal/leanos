//! USB-MIDI (classe Audio, subclasse 3 "MIDI Streaming"), versão 1.0.
//!
//! Os dados chegam num endpoint *bulk* em pacotes de 4 bytes:
//!   byte 0: número do "cabo" virtual (4 bits altos) + CIN (4 bits baixos,
//!           "Code Index Number": diz que tipo de mensagem é e quantos bytes vale)
//!   bytes 1-3: a mensagem MIDI propriamente dita (ex.: 0xB0 0x13 0x40 = CC 19 = 64)
//! Referência: "USB Device Class Definition for MIDI Devices" 1.0, capítulo 4.
//!
//! Os eventos vão para uma fila global; os programas leem com a syscall
//! `midi_read` como registros de 4 bytes: [dispositivo, status, dado1, dado2].

use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

static EVENTS: SpinLock<VecDeque<[u8; 4]>> = SpinLock::new(VecDeque::new());
static DEVICES: SpinLock<Vec<String>> = SpinLock::new(Vec::new());

/// Registra um dispositivo MIDI. Retorna o número dele (usado nos eventos).
pub fn register(name: String) -> u8 {
    DEVICES.lock(|d| {
        d.push(name);
        (d.len() - 1) as u8
    })
}

pub fn device_names() -> Vec<String> {
    DEVICES.lock(|d| d.clone())
}

/// Processa os bytes recebidos de um dispositivo (múltiplos de 4).
pub fn receive(dev: u8, data: &[u8]) {
    EVENTS.lock(|q| {
        for pkt in data.chunks_exact(4) {
            let cin = pkt[0] & 0x0F;
            if cin == 0 && pkt[1] == 0 {
                continue; // preenchimento (alguns aparelhos mandam pacotes zerados)
            }
            if q.len() >= 1024 {
                q.pop_front(); // ninguém está lendo: descarta os mais antigos
            }
            q.push_back([dev, pkt[1], pkt[2], pkt[3]]);
        }
    });
}

/// Tira até `max` eventos da fila.
pub fn take(max: usize) -> Vec<[u8; 4]> {
    EVENTS.lock(|q| {
        let n = q.len().min(max);
        q.drain(..n).collect()
    })
}
