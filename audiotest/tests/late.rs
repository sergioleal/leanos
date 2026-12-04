//! Modo TARDIO: simula o controlador USB (consome 1 pacote de 6 quadros por passo de 125 us) e o `rig` escrevendo blocos,
//! e confere que o audio sai inteiro e em ordem, e quanto atraso (em pacotes) ele sofre. A logica e a mesma do kernel
//! (`LateCursor::fill`); o que NAO e testado aqui e o hardware real (se o xHCI ja buscou o buffer antes da guarda).

use audiotest::usb_audio::LateCursor;
use std::collections::VecDeque;

const N: usize = 6; // quadros por pacote (48 kHz / 8000)

struct Sim {
    slots: Vec<[u32; N]>, // conteudo de cada pacote: 0 = silencio, senao o numero do quadro de audio
    pushed: u64,
    done: u64,
    pcm: VecDeque<u32>,
    cur: LateCursor,
    sent: Vec<u32>, // quadros de audio (nao zero) na ordem em que o "hardware" os enviou
    sent_at: Vec<u64>, // passo em que cada um foi enviado
}

impl Sim {
    fn new() -> Sim {
        Sim { slots: vec![[0; N]; 100_000], pushed: 0, done: 0, pcm: VecDeque::new(), cur: LateCursor::default(), sent: vec![], sent_at: vec![] }
    }

    /// Uma volta do servico: mantem `depth` pacotes em fila e preenche por cima, guarda `guard`.
    fn service(&mut self, depth: u64, guard: u64) {
        while self.pushed - self.done < depth {
            self.slots[self.pushed as usize] = [0; N];
            self.pushed += 1;
        }
        let safe = self.done + guard;
        let (done, pushed) = (self.done, self.pushed);
        let slots = &mut self.slots;
        let pcm = std::cell::RefCell::new(&mut self.pcm);
        self.cur.fill(
            done,
            safe,
            pushed,
            &|_| N,
            &mut || pcm.borrow().len(),
            &mut |s, off, take| {
                for k in 0..take {
                    slots[s as usize][off + k] = pcm.borrow_mut().pop_front().unwrap();
                }
            },
        );
    }

    /// O "hardware" envia o pacote `done` (os eventos chegam com `lag` pacotes de atraso: modelado em `run`).
    fn hw_send(&mut self, step: u64) {
        let s = self.slots[self.done as usize];
        for v in s {
            if v != 0 {
                self.sent.push(v);
                self.sent_at.push(step);
            }
        }
        self.done += 1;
    }
}

/// Roda `steps` passos: o rig escreve 32 quadros a cada 32/6 passos (media), com `jitter` passos de atraso em
/// blocos alternados. Devolve (sim, atraso medio em passos entre a escrita e o envio).
fn run(guard: u64, depth: u64, steps: u64, jitter: u64) -> (Sim, f64) {
    let mut sim = Sim::new();
    let mut next_frame = 1u32;
    let mut written_at: Vec<u64> = vec![0];
    let mut produced = 0u64; // quadros ja entregues ao pcm
    let mut block = 0u64;
    for step in 0..steps {
        // o rig escreve um bloco de 32 quadros quando o relogio de 6 quadros/passo chega a ele
        let due = (block + 1) * 32;
        let extra = if block % 2 == 1 { jitter } else { 0 };
        if step * 6 >= due + extra * 6 {
            for _ in 0..32 {
                sim.pcm.push_back(next_frame);
                written_at.push(step);
                next_frame += 1;
            }
            produced += 32;
            block += 1;
        }
        sim.service(depth, guard);
        sim.hw_send(step);
    }
    let _ = produced;
    let mut total = 0.0;
    for (i, &v) in sim.sent.iter().enumerate() {
        total += (sim.sent_at[i] - written_at[v as usize]) as f64;
    }
    let avg = if sim.sent.is_empty() { 0.0 } else { total / sim.sent.len() as f64 };
    (sim, avg)
}

#[test]
fn audio_sai_inteiro_e_em_ordem_com_guarda_pequena() {
    for guard in [2u64, 3, 4, 8, 16] {
        let (sim, _) = run(guard, 32, 5000, 0);
        assert!(!sim.sent.is_empty());
        // em ordem e sem buracos: quadros 1, 2, 3...
        for (i, &v) in sim.sent.iter().enumerate() {
            assert_eq!(v as usize, i + 1, "guarda {guard}: quadro fora de ordem/perdido na posicao {i}");
        }
        assert_eq!(sim.cur.jumps, 0, "guarda {guard}");
    }
}

#[test]
fn atraso_medio_acompanha_a_guarda_e_nao_a_fila() {
    // O atraso do audio e ~ guarda + a espera pelo bloco, independente da profundidade da fila (32).
    let (_, a2) = run(2, 32, 5000, 0);
    let (_, a8) = run(8, 32, 5000, 0);
    let (_, a20) = run(20, 32, 5000, 0);
    assert!(a2 < a8 && a8 < a20, "{a2} {a8} {a20}");
    assert!(a2 < 6.0, "guarda 2: atraso medio {a2} passos");
    assert!(a20 > 15.0 && a20 < 28.0, "guarda 20: atraso medio {a20} passos (a fila e 32)");
}

#[test]
fn bloco_atrasado_e_pulo_visivel_e_nao_corrompe_a_ordem() {
    // Blocos alternados chegam 6 passos atrasados com guarda pequena: a janela passa, o cursor pula (silencio no
    // meio), mas o que sai continua em ordem e sem duplicar; os pulos sao contados.
    let (sim, _) = run(2, 32, 5000, 6);
    let mut prev = 0;
    for &v in &sim.sent {
        assert!(v > prev, "quadro {v} depois de {prev}");
        prev = v;
    }
    assert!(sim.cur.jumps > 0, "devia ter pulado");
}

#[test]
fn guarda_0_nunca_conta_pulo_e_o_atraso_vai_para_late_done() {
    // P4 (docs/ENVELOPE_OPERACIONAL_XHCI.md): com guarda 0, safe == done, entao a janela `done <= cursor < safe` do `jumps` e vazia.
    // Um bloco atrasado deixa o cursor num pacote JA concluido: so `late_done` (novo no P4) mostra isso. A ordem continua intacta.
    let (sim, _) = run(0, 32, 5000, 6);
    let mut prev = 0;
    for &v in &sim.sent {
        assert!(v > prev, "quadro {v} depois de {prev}");
        prev = v;
    }
    assert_eq!(sim.cur.jumps, 0, "guarda 0 nao pode contar pulo");
    assert!(sim.cur.late_done > 0, "o atraso devia aparecer em late_done");
    // e sem atraso de bloco, guarda 0 nao registra nada
    let (sim0, _) = run(0, 32, 5000, 0);
    assert_eq!((sim0.cur.jumps, sim0.cur.late_done), (0, 0));
}
