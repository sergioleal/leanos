//! FIFINE AmpliGame D6 (USB 3142:0007): 15 teclas com tela LCD, 3 linhas x 5 colunas.
//!
//! É um clone do Mirabox StreamDock 293S ("protocolo v1"): fala por HID com
//! relatórios de 512 bytes. Os fatos do protocolo (comandos, formato da imagem,
//! mapa de teclas) vêm de uma implementação em Python já testada neste aparelho
//! (projeto d6 do usuário) e foram reescritos aqui do zero.
//!
//! Escrita: pacotes de 512 bytes começando com "CRT\0\0":
//!   DIS                          acorda a tela (na conexão)
//!   LIG 00 00 <0-100>            brilho
//!   CONNECT                      keepalive: a cada 8 s, senão o 1º toque depois
//!                                de ociosidade se perde
//!   CLE 00 00 00 FF              apaga todas as teclas
//!   BAT 00 00 <tam_hi> <tam_lo> <índice+1>   anuncia uma imagem; os bytes do
//!                                JPEG vêm nos pacotes seguintes (512 em 512,
//!                                o último completado com zeros)
//!   STP                          confirma: mostra o que foi enviado
//! Imagem: JPEG 100x100 já girado 180 graus. Um envio (BAT + dados) NÃO pode ser
//! intercalado com outros comandos: por isso a fila de envio recebe os pacotes
//! de uma imagem todos de uma vez.
//! Leitura: relatórios de 512 bytes; "ACK" nos bytes 0-2, byte 9 = tecla (1-15,
//! 0 = reset do aparelho), byte 10 = 1 apertada / 0 solta.
//! Descritor HID lido no Windows (hidapi, só leitura): 1 interface, usage page
//! 0xFFA0 / usage 1, PID 0007 rev 3.00; relatório de ENTRADA de 1 + 511 bytes e de
//! SAÍDA de 1 + 511 bytes, sem report ID, ou seja, 512 bytes nos dois sentidos.
//! ATENÇÃO ao mapa: as IMAGENS usam um índice espelhado (linhas de baixo para
//! cima), mas os TOQUES são lineares: tecla N-1 = posição visual (0 = canto
//! superior esquerdo, linha a linha).

use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

pub const VID: u16 = 0x3142;
pub const PID: u16 = 0x0007;
pub const PACKET: usize = 512;
const KEYS: usize = 15;
const KEEPALIVE_US: u64 = 8_000_000;

/// Posição visual -> índice de imagem do aparelho (veja a nota sobre o mapa).
const IMAGE_INDEX: [u8; KEYS] = [10, 11, 12, 13, 14, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4];

static PRESENT: AtomicBool = AtomicBool::new(false);
static TX: SpinLock<VecDeque<Vec<u8>>> = SpinLock::new(VecDeque::new());
static EVENTS: SpinLock<VecDeque<(u8, bool)>> = SpinLock::new(VecDeque::new());
static LAST_KEEPALIVE_US: AtomicU64 = AtomicU64::new(0);
static WRITE_ERRORS: AtomicU32 = AtomicU32::new(0);
/// Instante (us) em que o D6 foi (re)detectado e ultimo reenvio da inicializacao. Depois de um hotplug o aparelho acabou de
/// ligar: a parte USB responde logo, mas o firmware dos comandos demora a subir e perde o DIS/CONNECT mandados cedo demais.
/// Por isso a inicializacao (DIS, brilho, CONNECT) e REPETIDA a cada 1 s durante os primeiros 12 s.
static INIT_SINCE_US: AtomicU64 = AtomicU64::new(0);
static INIT_LAST_US: AtomicU64 = AtomicU64::new(0);
const INIT_WINDOW_US: u64 = 12_000_000;
const INIT_EVERY_US: u64 = 1_000_000;

pub fn write_errors() -> u32 {
    WRITE_ERRORS.load(Ordering::Relaxed)
}

pub fn present() -> bool {
    PRESENT.load(Ordering::Relaxed)
}

/// Chamado pelo driver USB quando o D6 é encontrado: acorda e acende a tela.
pub fn mark_present() {
    PRESENT.store(true, Ordering::Relaxed);
    command(b"DIS");
    brightness(80);
    let now = crate::arch::timer::uptime_us();
    INIT_SINCE_US.store(now, Ordering::Relaxed);
    INIT_LAST_US.store(now, Ordering::Relaxed);
}

/// O D6 foi desconectado: esquece a fila de envio e os eventos pendentes.
pub fn mark_absent() {
    PRESENT.store(false, Ordering::Relaxed);
    TX.lock(|q| q.clear());
    EVENTS.lock(|q| q.clear());
}

/// Enfileira um comando "CRT\0\0" + `body`, completado com zeros até 512 bytes.
pub fn command(body: &[u8]) {
    let mut p = alloc::vec![0u8; PACKET];
    p[..5].copy_from_slice(b"CRT\0\0");
    let n = body.len().min(PACKET - 5);
    p[5..5 + n].copy_from_slice(&body[..n]);
    TX.lock(|q| q.push_back(p));
}

pub fn clear() {
    command(b"CLE\0\0\0\xff");
}

pub fn commit() {
    command(b"STP");
}

pub fn brightness(pct: u8) {
    command(&[b'L', b'I', b'G', 0, 0, pct.min(100)]);
}

/// Enfileira uma imagem JPEG para a tecla na posição visual `pos`.
/// Os pacotes entram todos juntos (nada pode ser intercalado no meio).
pub fn image(pos: usize, jpeg: &[u8]) -> bool {
    if pos >= KEYS || jpeg.is_empty() || jpeg.len() > 0xFFFF {
        return false;
    }
    let n = jpeg.len();
    let mut packets = Vec::with_capacity(1 + n.div_ceil(PACKET));
    let mut bat = alloc::vec![0u8; PACKET];
    bat[..5].copy_from_slice(b"CRT\0\0");
    bat[5..10].copy_from_slice(b"BAT\0\0");
    bat[10] = (n >> 8) as u8;
    bat[11] = n as u8;
    bat[12] = IMAGE_INDEX[pos] + 1;
    packets.push(bat);
    for chunk in jpeg.chunks(PACKET) {
        let mut p = alloc::vec![0u8; PACKET];
        p[..chunk.len()].copy_from_slice(chunk);
        packets.push(p);
    }
    TX.lock(|q| q.extend(packets));
    true
}

pub fn next_tx() -> Option<Vec<u8>> {
    TX.lock(|q| q.pop_front())
}

pub fn tx_pending() -> usize {
    TX.lock(|q| q.len())
}

/// Descarta tudo que estava na fila de envio (depois de um erro de escrita).
pub fn drop_tx() {
    TX.lock(|q| q.clear());
}

/// Registra uma falha de escrita; retorna true só nas primeiras (para não poluir a tela).
pub fn note_write_error() -> bool {
    WRITE_ERRORS.fetch_add(1, Ordering::Relaxed) < 3
}

/// Keepalive: chamado com frequência pela thread USB, só age a cada 8 s.
pub fn keepalive_tick(now_us: u64) {
    // janela de reinicializacao logo depois de (re)conectar: DIS + brilho + CONNECT a cada 1 s
    if present() {
        let since = INIT_SINCE_US.load(Ordering::Relaxed);
        if now_us.saturating_sub(since) < INIT_WINDOW_US && now_us.saturating_sub(INIT_LAST_US.load(Ordering::Relaxed)) >= INIT_EVERY_US && tx_pending() == 0 {
            INIT_LAST_US.store(now_us, Ordering::Relaxed);
            command(b"DIS");
            brightness(80);
            command(b"CONNECT");
        }
    }
    if present() && now_us.saturating_sub(LAST_KEEPALIVE_US.load(Ordering::Relaxed)) >= KEEPALIVE_US {
        LAST_KEEPALIVE_US.store(now_us, Ordering::Relaxed);
        command(b"CONNECT");
    }
}

/// Interpreta um relatório recebido do aparelho.
pub fn parse_report(data: &[u8]) {
    if data.len() >= 11 && &data[..3] == b"ACK" {
        let (key, state) = (data[9], data[10]);
        if (1..=KEYS as u8).contains(&key) {
            push_event(key - 1, state != 0);
        }
    }
}

pub fn push_event(pos: u8, pressed: bool) {
    EVENTS.lock(|q| {
        if q.len() < 64 {
            q.push_back((pos, pressed));
        }
    });
}

pub fn pop_event() -> Option<(u8, bool)> {
    EVENTS.lock(|q| q.pop_front())
}

// ---------------------------------------------------------------------
// Modo de demonstração (feature `demo_deck`): o QEMU não tem o D6. Em vez de
// USB, a fila de envio é lida aqui, o protocolo é conferido e o resumo vai
// para a tela; e uma thread "aperta" teclas para testar a navegação.
// ---------------------------------------------------------------------

#[cfg(feature = "demo_deck")]
static DEMO_STP: AtomicU32 = AtomicU32::new(0);

#[cfg(feature = "demo_deck")]
struct DemoState {
    expect: usize,
    got: usize,
    images: u32,
    bytes: usize,
    jpeg_ok: bool,
    first_chunk: bool,
}

#[cfg(feature = "demo_deck")]
static DEMO: SpinLock<DemoState> =
    SpinLock::new(DemoState { expect: 0, got: 0, images: 0, bytes: 0, jpeg_ok: true, first_chunk: false });

#[cfg(feature = "demo_deck")]
pub fn demo_flush() {
    while let Some(p) = next_tx() {
        if &p[..5] == b"CRT\0\0" {
            let cmd = &p[5..8];
            if cmd == b"BAT" {
                DEMO.lock(|d| {
                    d.expect = (p[10] as usize) << 8 | p[11] as usize;
                    d.got = 0;
                    d.first_chunk = true;
                });
            } else if cmd == b"STP" {
                let (images, bytes, ok) = DEMO.lock(|d| {
                    let r = (d.images, d.bytes, d.jpeg_ok);
                    *d = DemoState { expect: 0, got: 0, images: 0, bytes: 0, jpeg_ok: true, first_chunk: false };
                    r
                });
                crate::println!("[deck-demo] STP: {images} imagens, {bytes} bytes de JPEG, cabecalhos FFD8 ok: {ok}");
                DEMO_STP.fetch_add(1, Ordering::Relaxed);
            } else if cmd == b"CLE" {
                crate::println!("[deck-demo] CLE (apaga as teclas)");
            }
        } else {
            DEMO.lock(|d| {
                if d.expect == 0 {
                    return;
                }
                if d.first_chunk {
                    d.jpeg_ok &= p[0] == 0xFF && p[1] == 0xD8;
                    d.first_chunk = false;
                }
                let take = PACKET.min(d.expect - d.got);
                d.got += take;
                d.bytes += take;
                if d.got >= d.expect {
                    d.images += 1;
                    d.expect = 0;
                }
            });
        }
    }
}

/// Roteiro de teclas do D6 simulado: (a partir de quantos "STP" já vistos, tecla).
/// Cada STP é uma tela nova do aparelho (todo app que fecha apaga as teclas, e isso também
/// conta). Ordem: 1 menu, 2 calculadora, 3 apagar, 4 menu, 5 screenshot, 6 apagar, 7 menu,
/// 8 monitor MIDI, 9 apagar, 10 menu, 11 shell, 12 menu (o shell sai sem apagar), 13 File
/// Commander (teclas dele: 0 cima, 1 baixo, 2 Enter, 3 Tab, 4 Voltar, 5 Ver, 6 Hex, 7 Copia,
/// 8 Move, 9 Pasta, 10 Apaga, 11 Renomear, 12 PgUp, 13 PgDn, 14 Menu), 14 apagar, 15 menu.
#[cfg(feature = "demo_deck")]
const DEMO_SCRIPT: &[(u32, u8)] = &[
    (1, 0),   // menu: abre a Calculadora
    (2, 6),   // calculadora: x2
    (2, 14),  // calculadora: =
    (2, 10),  // calculadora: Menu
    (4, 1),   // menu: abre o Screenshot
    (5, 0),   // screenshot: Capturar
    (5, 14),  // screenshot: Menu
    (7, 2),   // menu: abre o Monitor MIDI
    (8, 0),   // monitor MIDI: Pausar
    (8, 1),   // monitor MIDI: Limpar
    (8, 14),  // monitor MIDI: Menu
    (10, 3),  // menu: abre o Shell
    // Shell: o Tab completa (teclado simulado). 0xFE espera 5 s (o /init.sh ainda esta rodando e descartaria
    // as teclas), 0xFC digita a proxima string de DEMO_TEXT.
    (11, 0xFE),
    (11, 0xFE),
    (11, 0xFC), // ls /tabtest/al<Tab><Tab>: prefixo comum e depois a lista
    (11, 0xFC), // cat /tabtest/ze<Tab>: completa o nome longo e o cat mostra o conteudo
    (11, 0xFC), // cat /tabtest/arq<Tab>: nome com espaco, escapado
    (11, 0xFC), // ls /tabtest/pa<Tab>: pasta ganha a barra
    (11, 0xFC), // echo $PA<Tab>: variavel
    (11, 0xFC), // mid<Tab>: comando de /bin
    (11, 0xFC), // echo hist-um<Enter>: vai para o historico
    (11, 0xFC), // !!<Enter>: o shell mostra o comando expandido e o repete
    (11, 0xFC), // !ec<Enter>: idem, pelo prefixo
    (11, 0xFC), // eco<Enter>: programa em primeiro plano que espera teclas
    (11, 0xFE), // deixa o eco rodar
    (11, 0xFC), // Ctrl+C: o kernel mata o eco (primeiro plano) e o shell volta ao prompt
    (11, 0xFC), // echo hist-um
    (11, 0xFC), // !!
    (11, 0xFC), // !ec
    (11, 14), // shell: Menu
    // File Commander. Painel esquerdo "/" (BIN, LEIAME.TXT), direito "/BIN". Teclas do fc (= F1..F15): 0 Ajuda, 1 Renom, 2 Ver, 3 Hex, 4 Copia, 5 Move, 6 Pasta, 7 Apaga, 8 Cima, 9 Baixo, 10 Enter, 11 Tab, 12 Voltar, 13 Pag, 14 Menu.
    (12, 5),  // menu: abre o File Commander
    (13, 13), // Pag: vai ao fim da lista (o ultimo item da raiz e sempre um arquivo, p.ex. um nome longo)
    (13, 2),  // Ver
    (13, 12),  // Voltar: fecha o visualizador
    (13, 4),  // Copia (para /BIN/LEIAME.TXT)
    (13, 10),  // Enter: confirma o nome
    (13, 11),  // Tab: painel direito (/BIN, com a copia selecionada)
    (13, 5),  // Move (para /LEIAME.TXT, que ja existe)
    (13, 10),  // Enter: confirma o nome
    (13, 10),  // Enter: sim, sobrescrever
    (13, 6),  // Pasta (NOVA em /BIN)
    (13, 10),  // Enter
    (13, 7), // Apaga (NOVA)
    (13, 10),  // Enter: sim
    (13, 11),  // Tab: painel esquerdo ("/")
    (13, 6),  // Pasta (nova em /)
    (13, 10),  // Enter
    (13, 10),  // Enter: entra em /NOVA
    (13, 11),  // Tab: painel direito (/BIN)
    (13, 12),  // Voltar: direito sobe para "/"
    (13, 4),  // Copia a pasta BIN para /NOVA/BIN (recursivo)
    (13, 10),  // Enter
    (13, 0xFC), // digita "nova": a selecao vai para a pasta pelo NOME (nao pela posicao: com o exFAT a raiz tem /dados)
    (13, 7), // Apaga a pasta NOVA e tudo dentro (recursivo)
    (13, 10),  // Enter: sim
    (13, 0xFC), // digita "bin": a selecao vai para a pasta bin pelo NOME
    (13, 10),  // Enter: o painel direito entra em /BIN
    (13, 9),  // baixo: primeiro arquivo
    (13, 2),  // Ver: abre o visualizador
    (13, 14), // Menu: sai com o visualizador aberto (o estado é guardado)
    // Estado dos apps: abrir de novo restaura (STP 14 apagar, 15 menu, 16 fc, 17 apagar, 18 menu,
    // 19 calculadora).
    (15, 5),  // menu: abre o File Commander de novo (o visualizador volta aberto)
    // File Commander, 2a sessao (o visualizador voltou aberto): fecha e testa MARCAR VARIOS. Valores
    // >= 0x20 nao sao teclas do D6: o roteiro injeta esse caractere no teclado (0x84 = Home, 0x20 =
    // Espaco = marca, 0x2A = '*'). A raiz do cartao de teste tem /0lote (a.txt b.txt c.txt) e
    // /1destino (vazia), as duas primeiras pastas da lista.
    (16, 12),  // Voltar: fecha o visualizador
    (16, 11),  // Tab: painel esquerdo (o direito era o ativo quando o fc fechou)
    (16, 0x84), // Home: painel esquerdo no topo (0lote)
    (16, 10),  // Enter: entra em /0lote
    (16, 9),   // baixo: a.txt
    (16, 0x20), // marca a.txt (e desce)
    (16, 0x20), // marca b.txt (e desce)
    (16, 11),  // Tab: painel direito
    (16, 12),  // Voltar: o direito sobe para "/"
    (16, 0x84), // Home: 0lote
    (16, 9),   // baixo: 1destino
    (16, 10),  // Enter: o direito entra em /1destino
    (16, 11),  // Tab: painel esquerdo (/0lote)
    (16, 4),   // Copia os marcados (para /1destino)
    (16, 10),  // Enter
    (16, 0x20), // marca c.txt
    (16, 5),   // Move o marcado (c.txt) para /1destino
    (16, 10),  // Enter
    (16, 11),  // Tab: painel direito (/1destino: a, b, c)
    (16, 0x2A), // '*': marca todos os arquivos
    (16, 7),   // Apaga os marcados
    (16, 10),  // Enter: sim
    (16, 14),  // Menu: sai
    (18, 0),  // menu: abre a Calculadora de novo
    (19, 10), // calculadora: Menu
    // Modo gráfico: abre o app de exemplo (biblioteca /LIB/GFX) e o deixa rodando; a tela final
    // capturada pelo teste precisa ser o desenho dele (STP 20 apagar, 21 menu).
    (21, 6),  // menu: abre o gfxdemo
    (22, 0),  // gfxdemo: tecla Modo (o padrao e o redesenho parcial; passa a tela cheia)
    (22, 14), // gfxdemo: Menu (sai do modo grafico: o console volta a desenhar)
    (24, 6),  // menu: abre o gfxdemo de novo (biblioteca ja carregada; redesenho parcial)
    (25, 1),  // gfxdemo: tecla Bench (mede a escrita na tela) e o deixa rodando
];

/// Textos que o roteiro digita no teclado (um por entrada 0xFC). \t = Tab, \n = Enter, \x03 = Ctrl+C.
#[cfg(feature = "demo_deck")]
const DEMO_TEXT: &[&str] = &[
    "ls /tabtest/al\t\t\x03",
    "cat /tabtest/ze\t\n",
    "cat /tabtest/arq\t\n",
    "ls /tabtest/pa\t\x03",
    "echo $PA\t\x03",
    "mid\t\x03",
    "echo hist-um\n",
    "!!\n",
    "!ec\n",
    "eco\n",
    "\x03",
    "echo hist-um\n",
    "!!\n",
    "!ec\n",
    "nova",
    "bin",
];

#[cfg(feature = "demo_deck")]
pub extern "C" fn demo_thread(_: usize) {
    let mut text = DEMO_TEXT.iter();
    for &(stp, pos) in DEMO_SCRIPT {
        while DEMO_STP.load(Ordering::Relaxed) < stp {
            crate::task::ksleep(100);
        }
        crate::task::ksleep(1200);
        if pos == 0xFE {
            crate::task::ksleep(5000); // espera (deixa um programa terminar)
        } else if pos == 0xFC {
            // Digita a proxima string no teclado, uma tecla a cada 150 ms.
            for &b in text.next().map_or(&[][..], |t| t.as_bytes()) {
                crate::input::push(b);
                crate::task::ksleep(150);
            }
        } else if pos >= 0x20 {
            crate::input::push(pos); // caractere do teclado (veja o roteiro acima)
        } else {
            push_event(pos, true);
            crate::task::ksleep(80);
            push_event(pos, false);
        }
    }
    // Fim do roteiro: grava o estado dos apps no cartao (o menu faz isso ao reiniciar).
    crate::task::ksleep(1500);
    let _ = crate::state::persist();
}
