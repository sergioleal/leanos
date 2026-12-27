//! Syscalls: como programas de usuário pedem coisas ao kernel.
//!
//! Convenção (igual à do Linux em AArch64): número em x8, argumentos em
//! x0..x5, instrução `svc #0`, resultado volta em x0 (u64::MAX = erro).

use crate::arch::exception::{describe, TrapFrame, EC_SVC64};
use crate::arch::timer;
use crate::{console, fs, task};
use alloc::string::String;

pub const SYS_EXIT: u64 = 0; // exit(code)
pub const SYS_WRITE: u64 = 1; // write(ptr, len) -> bytes escritos
pub const SYS_YIELD: u64 = 2; // yield()
pub const SYS_SLEEP: u64 = 3; // sleep(ms)
pub const SYS_GETPID: u64 = 4; // getpid() -> id
pub const SYS_UPTIME: u64 = 5; // uptime() -> milissegundos
pub const SYS_CPU: u64 = 6; // cpu() -> número do core em que está rodando
pub const SYS_READFILE: u64 = 7; // readfile(path, len, buf, buflen) -> bytes lidos
pub const SYS_READDIR: u64 = 8; // readdir(path, len, buf, buflen) -> bytes ("nome\n"...)
pub const SYS_SPAWN: u64 = 9; // spawn(path, len, args, argslen) -> pid
pub const SYS_GETCHAR: u64 = 10; // getchar() -> tecla, ou erro se não há nenhuma (não bloqueia)
pub const SYS_WAIT: u64 = 11; // wait(pid) -> código de saída, ou RUNNING
pub const SYS_PS: u64 = 12; // ps(buf, buflen) -> bytes (tabela de processos)
pub const SYS_KILL: u64 = 13; // kill(pid) -> 0
pub const SYS_REBOOT: u64 = 14; // reboot(modo): 0 = reiniciar, 1 = desligar
pub const SYS_SYSINFO: u64 = 15; // sysinfo(buf, buflen) -> bytes (texto)
pub const SYS_USB_LIST: u64 = 16; // usb_list(buf, buflen) -> bytes (texto, um dispositivo por linha)
pub const SYS_MIDI_READ: u64 = 17; // midi_read(buf, buflen) -> bytes (eventos de 4 bytes)
pub const SYS_MIDI_LIST: u64 = 18; // midi_list(buf, buflen) -> bytes ("N: nome" por linha)
/// deck(op, arg, ptr, len): controla o FIFINE D6. op: 0 presente?, 1 apaga, 2 imagem
/// (arg = posição 0-14, ptr/len = JPEG), 3 confirma (mostra), 4 brilho (arg = 0-100),
/// 5 próximo evento de tecla (pos | apertada << 8), 6 pacotes ainda na fila de envio.
pub const SYS_DECK: u64 = 19;
/// dmesg(buf, buflen, linhas) -> bytes: as últimas linhas do log do kernel.
pub const SYS_DMESG: u64 = 20;
/// screen(op, ptr, len): captura de tela. op: 0 guarda a tela atual, 1 mostra a cópia
/// guardada, 2 tamanho da cópia (largura | altura << 16), 3 começa a gravar o BMP no
/// cartão (retorna o tamanho), 4 grava mais um pedaço (retorna a porcentagem),
/// 5 conclui (retorna o número do arquivo), 6 texto do último erro.
pub const SYS_SCREEN: u64 = 21;
/// display(op, ...): segundo monitor. Argumentos em x0..x5 (x0 = op):
/// 0 quantas telas livres para programas (0 ou 1); 1 tamanho (largura | altura << 16);
/// 2 preenche (x1 = cor 0xRRGGBB, x2 = x | y << 16 | w << 32 | h << 48);
/// 3 desenha linhas BGRX de 32 bits (x1 = y | largura << 16, x2 = ptr, x3 = bytes);
/// 4 texto (x1 = ptr, x2 = len, x3 = x | y << 16 | escala << 32, x4 = cor, x5 = fundo).
pub const SYS_DISPLAY: u64 = 22;
/// fs(op, ...): gerenciador de arquivos. Argumentos em x0..x4 (x0 = op, caminhos = ptr, len):
/// 0 mkdir(x1,x2); 1 apaga arquivo/diretório vazio (x1,x2); 2 move/renomeia (x1,x2 -> x3,x4);
/// 3 copia arquivo (x1,x2 -> x3,x4); 4 espaço livre em KiB; 5 espaço total em KiB (4 e 5 aceitam um
/// caminho em x1,x2: o df desse volume, "/dados/..." = exFAT; sem caminho, a FAT32 de boot);
/// 6 lista com tamanhos (path x1,x2; buf x3,x4): linhas "NOME[/]\tBYTES"; 7 texto do último erro
/// (buf x1, len x2); 8 existe? (path x1,x2): tamanho | (1 << 60 se for diretório); 9 grava o arquivo
/// (path x1,x2; dados x3,x4, até 60 KiB): cria ou troca o conteúdo; 10 lê por faixa
/// (path x1,x2; buffer x3 + tamanho x4; deslocamento x5): retorna os bytes lidos (0 = fim do arquivo),
/// sem limite de tamanho do arquivo (o kernel lê em pedaços de 32 KiB); 11 como o 8, mas com o
/// tamanho em 64 bits (bit 60 continua sendo "é diretório", então vale até 1 EiB); GRAVAÇÃO EM ETAPAS de um arquivo
/// novo em /dados, de qualquer tamanho e sem guardá-lo na RAM (uma por vez): 12 começa (path x1,x2; tamanho total
/// x3), 13 entrega bytes (ptr x1, len x2; retorna quantos aceitou), 14 conclui (o arquivo só aparece agora; erro se
/// faltarem bytes), 15 desiste (libera o espaço); 16 sdinfo (buffer x1, tamanho x2, modo x3): identificação e
/// desempenho do cartão em texto `chave=valor` (modo 0 identificação, 1 estatísticas do driver, 2 zera, 3 microbench).
pub const SYS_FS: u64 = 23;
/// state(op, ptr, len): estado do app (a chave é o nome do processo). 0 lê (ptr/len = buffer)
/// e retorna os bytes; 1 guarda (ptr/len = dados); 2 esquece; 3 grava o estado de todos os apps
/// no cartão (retorna quantos); 4 lê o relógio (segundos unix); 5 acerta o relógio (x1 = segundos unix).
pub const SYS_STATE: u64 = 24;
/// nic(op, ...): placa de rede crua para a biblioteca /LIB/NET (veja src/net). Um processo por vez.
/// 0 abre (exclusivo); 1 fecha; 2 info (buf x1, len x2): texto com a placa e o MAC; 3 recv (buf x1,
/// len x2) -> bytes do quadro (0 = nenhum); 4 send (ptr x1, len x2) -> 0 / erro.
/// Depuração do RP1 (Pi 500; janela 0x1F_0000_0000..+16 MiB): 5 lê o registrador de 32 bits em x1;
/// 6 escreve x2 em x1 -> 0 / erro.
pub const SYS_NIC: u64 = 30;
/// lib(op, ptr, len): bibliotecas compartilhadas (/LIB/<NOME>, veja shlib.rs). op 0: mapeia a
/// biblioteca cujo nome está em ptr/len no processo e retorna o ponto de entrada (a função que
/// devolve a tabela de funções dela). (Números 40 e 41: longe dos usados por outras frentes.)
pub const SYS_LIB: u64 = 40;
/// thread_spawn(entrada, arg, sp): cria uma thread NO MESMO processo (compartilha a memória): executa
/// `entrada(arg)` em modo usuário com a pilha que termina em `sp` (memória do próprio programa, até 8 threads
/// por processo). Retorna o id da thread ou ERR. A thread termina com `thread_exit`.
pub const SYS_THREAD_SPAWN: u64 = 44;
/// thread_exit(): termina só a thread atual (a thread principal encerra o processo todo).
pub const SYS_THREAD_EXIT: u64 = 46;
/// audio_read(ptr, quadros): tira quadros da captura de áudio USB (entrada da Quantum ES 2) para
/// `ptr` (L, R intercalados, i32 de 24 bits com sinal). Retorna quantos copiou (0 = nada novo ainda) ou
/// ERR se não há entrada de áudio ligada. Não bloqueia. Máximo de 4096 quadros por chamada.
pub const SYS_AUDIO_READ: u64 = 43;
/// stats(ptr, len): preenche um vetor de 16 u64 (little-endian) com os números do sistema (veja
/// `ulib::stats`): 0 uptime ms, 1..4 ticks ociosos de cada núcleo, 5 núcleos ativos, 6 temperatura (m°C),
/// 7 clock do ARM medido (Hz), 8 flags de estrangulamento (6, 7 e 8 = u64::MAX sem firmware), 9 RAM livre
/// KiB, 10 RAM total KiB, 11 heap usado KiB, 12 heap livre KiB, 13 threads, 14 ticks por segundo.
pub const SYS_STATS: u64 = 42;
/// gfx(op, ...): modo gráfico da tela principal (veja gfx.rs). Argumentos em x0..x3:
/// 0 entra (retorna largura | altura << 16); 1 sai; 2 desenha linhas (x1 = y | largura << 16,
/// x2 = ptr de pixels 0x00RRGGBB, x3 = quantidade de pixels); 3 preenche retângulo (x1 = 0xRRGGBB,
/// x2 = x | y << 16 | w << 32 | h << 48); 4 desenha um retângulo de uma imagem maior (x1 = x | y << 16 |
/// w << 32 | h << 48, x2 = ptr do canto superior esquerdo do retângulo na imagem, x3 = pixels por linha
/// da imagem, x4 = quantos pixels há de x2 até o fim da última linha do retângulo).
pub const SYS_GFX: u64 = 41;
/// rt(on): marca a thread como "tempo real" (audio). Com ao menos uma thread rt, os cores 2 e 3 so
/// rodam threads rt (e as demais ficam nos cores 0 e 1); a thread migra na hora. 0 desliga.
pub const SYS_RT: u64 = 25;
/// audio_write(ptr, quadros): coloca quadros estereo (L,R em i32 de 24 bits) na fila da saida de
/// audio USB; devolve quantos coube (nao bloqueia).
pub const SYS_AUDIO_WRITE: u64 = 26;
/// audio_info(buf, buflen): texto com o estado da saida de audio.
pub const SYS_AUDIO_INFO: u64 = 27;
/// plugin(path, len, base): carrega o modulo de plugin LOPS `/plugins/<nome>.plg` (ELF PIE) no
/// processo, com a base `base` dentro da janela de modulos; devolve o endereco do ponto de entrada.
pub const SYS_PLUGIN: u64 = 45;
/// audio_lat(lead_us): modo de baixa latencia do audio USB. `lead_us` > 0 liga (a thread de audio passa
/// a rodar sem dormir num core reservado e a saida fica adiantada so `lead_us` microssegundos); 0 desliga.
pub const SYS_AUDIO_LAT: u64 = 47;
/// audio_soak(op, x1, x2): medida do round trip dentro da thread de audio (core 3). op 0 liga (x1 = intervalo em ms), 1 desliga,
/// 2 texto da janela (x1 = buffer, x2 = tamanho; zera a janela), 3 texto de tudo, 4 rastreio dos ultimos cliques,
/// 5 extremos globais (P99,9, maior latencia e o minuto, cliques acima de 3 ms).
pub const SYS_AUDIO_SOAK: u64 = 48;
/// quiet(on): liga (1) ou desliga (0) o modo silencioso dos testes: a saida dos outros processos some da tela
/// ate o dono (quem ligou) desligar ou sair. Ver `console::set_quiet`.
pub const SYS_QUIET: u64 = 49;
/// core_count(ptr, len): contadores por nucleo SO LEITURA, sem firmware (barato, para ler a cada 1 s dentro de uma medida): 12 u64
/// little-endian = ticks do timer c0..c3, IRQs do GIC c0..c3, espurias c0..c3; depois (16 u64) 2 reservados (u64::MAX), pulos da
/// janela do tardio (LATE_JUMPS) e pacotes ja concluidos (LATE_DONE), contadores que ja existiam. Copia o que couber.
pub const SYS_CORE_COUNT: u64 = 50;

const ERR: u64 = u64::MAX;
/// Resposta do `wait` quando o processo ainda está rodando.
const RUNNING: u64 = u64::MAX - 1;
const MAX_PATH: usize = 256;

/// Exceção síncrona vinda do EL0: syscall, ou o programa fez algo proibido.
pub fn handle_el0_sync(frame: *mut TrapFrame) -> *mut TrapFrame {
    let f = unsafe { &*frame };
    if f.ec() == EC_SVC64 {
        return dispatch(frame);
    }
    // O programa errou: mata só ele, o resto do sistema segue.
    let (what, detail) = describe(f);
    console::set_fg(0xFF, 0xA0, 0x40);
    crate::println!(
        "[kernel] processo {} ({}) morto: {} {} em {:#x} (pc={:#x})",
        task::current_id(),
        task::current_name(),
        what,
        detail,
        f.far,
        f.elr
    );
    console::set_fg(0xE0, 0xE0, 0xE0);
    task::exit_current(frame, -1)
}

pub fn dispatch(frame: *mut TrapFrame) -> *mut TrapFrame {
    let f = unsafe { &mut *frame };
    let a = [f.x[0] as usize, f.x[1] as usize, f.x[2] as usize, f.x[3] as usize];
    match f.x[8] {
        SYS_EXIT => return task::exit_current(frame, a[0] as i64),
        SYS_YIELD => return task::yield_now(frame),
        SYS_RT => return task::set_rt(frame, if a[0] > 1 && !f.from_user() { a[0] as u64 } else { (a[0] != 0) as u64 }),
        SYS_AUDIO_WRITE => {
            let frames = a[1].min(2048);
            if !user_ok(f, a[0], frames * 8, false) {
                f.x[0] = ERR;
                return frame;
            }
            let src = unsafe { core::slice::from_raw_parts(a[0] as *const i32, frames * 2) };
            let aceitos = crate::drivers::usb_audio::pcm_write(src);
            crate::drivers::traco::rec(5, 0, aceitos as u32, crate::drivers::usb_audio::PCM_IN_TOT.load(core::sync::atomic::Ordering::Relaxed), frames as u64);
            f.x[0] = aceitos as u64;
        }
        SYS_PLUGIN => f.x[0] = sys_plugin(f),
        SYS_AUDIO_SOAK => match a[0] {
            #[cfg(feature = "exp_ablacao")]
            40 => {
                // EXPERIMENTAL (plano de bloqueios, fase 2): bit 0 = q_probe desligada, bit 1 = fila PCM SPSC; 0 = tudo normal
                crate::drivers::usb_audio::exp_set(a[1] as u32);
                f.x[0] = 0;
            }
            #[cfg(feature = "exp_ablacao")]
            41 => {
                crate::drivers::usb_audio::exp_selftest();
                f.x[0] = 0;
            }
            0 => {
                crate::drivers::usb_audio::set_owner(crate::task::current_group());
                crate::drivers::audio_soak::start(a[1] as u32);
                f.x[0] = 0;
            }
            1 => {
                crate::drivers::audio_soak::stop();
                f.x[0] = 0;
            }
            6 => {
                crate::drivers::audio_soak::set_threshold(a[1] as u32);
                f.x[0] = 0;
            }
            7 => {
                crate::drivers::audio_soak::set_align(a[1] != 0);
                f.x[0] = 0;
            }
            8 => {
                crate::drivers::audio_soak::set_continuous(a[1] != 0);
                f.x[0] = 0;
            }
            11 => {
                crate::drivers::audio_soak::set_warmup(a[1] as u32);
                f.x[0] = 0;
            }
            12 => {
                crate::drivers::audio_soak::set_malha_modo(a[1].min(2) as u32);
                f.x[0] = 0;
            }
            17 => {
                // taxa pedida para o PROXIMO inicio completo do fluxo (0 = 48 kHz); quem pede reinicia com a op 9 arg 1
                crate::drivers::usb_audio::WANT_RATE.store(a[1] as u32, core::sync::atomic::Ordering::Relaxed);
                f.x[0] = 0;
            }
            18 => {
                let t = crate::drivers::usb_audio::diag_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            16 => {
                crate::drivers::usb_audio::LATE_DEPTH_RT.store((a[1] as u32).clamp(1, 32), core::sync::atomic::Ordering::Relaxed);
                f.x[0] = 0;
            }
            22 => {
                // contadores por pacote IN/OUT acumulados (Core fase 1; nao zera)
                let t = crate::drivers::usb_audio::pkt_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            15 => {
                let t = crate::drivers::usb_audio::q_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            14 => {
                crate::drivers::audio_soak::mark(a[1] as u32);
                f.x[0] = 0;
            }
            13 => {
                let t = crate::drivers::audio_soak::pairs_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            // traco T0-T10 (etapa 5 do P2, drivers/traco.rs): 19 arma (arg 1) ou desarma (0); 20 copia as entradas (buf, tamanho, a partir
            // da entrada a[3]); 21 estado e posicoes (texto)
            19 => {
                crate::drivers::traco::armar(a[1] != 0);
                f.x[0] = 0;
            }
            20 => {
                let mut tmp = alloc::vec![0u8; a[2].min(4 << 20) / 32 * 32];
                let k = crate::drivers::traco::copia(&mut tmp, a[3]);
                f.x[0] = copy_out(f, &tmp[..k], a[1], a[2]);
            }
            21 => {
                let t = crate::drivers::traco::texto();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            // transporte (docs/transport, R1b): 23 liga (1) ou desliga (0) a sentinela do IN; 24 copia os registros (buf, tamanho, a partir
            // do registro a[3]); 25 estado (texto)
            23 => {
                crate::drivers::transport_exp::set(a[1] != 0);
                f.x[0] = 0;
            }
            24 => {
                let mut tmp = alloc::vec![0u8; a[2].min(4 << 20) / 32 * 32];
                let k = crate::drivers::transport_exp::copia(&mut tmp, a[3]);
                f.x[0] = copy_out(f, &tmp[..k], a[1], a[2]);
            }
            // sincronia de partida entre os nucleos 3 e 2 (bloqueio12): 28 = modo (bit 0: 3->2, bit 1: 2->3; antes de `set_latency`), 29 = estado, 30 = PRIME do rig
            28 => {
                crate::drivers::usb_audio::SYNC_MODE.store(a[1] as u32 & 3, core::sync::atomic::Ordering::Relaxed);
                f.x[0] = 0;
            }
            29 => f.x[0] = crate::drivers::usb_audio::sync_estado(),
            30 => {
                crate::drivers::usb_audio::sync_prime();
                f.x[0] = 0;
            }
            // ping entre nucleos (`rig ping`): 31 = roda (arg = modo << 32 | n), 32 = texto
            31 => f.x[0] = crate::drivers::usb_audio::ping_roda((a[1] >> 32) as u32, a[1] as u32),
            33 => f.x[0] = crate::drivers::usb_audio::esp_espera(),
            36 => {
                let t = crate::drivers::audio_soak::text(3); // CSV por clique (bloqueio13)
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            34 => {
                crate::drivers::usb_audio::esp_liga(a[1] as u32); // 0 = polling (o de hoje), 1 = WFE+SEV, 2 = LDAXR+WFE sem SEV; zera as estatisticas
                f.x[0] = 0;
            }
            35 => {
                let t = crate::drivers::usb_audio::esp_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            32 => {
                let t = crate::drivers::usb_audio::ping_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            27 => {
                crate::drivers::usb_audio::trava_liga(a[1] != 0); // medida da trava da fila PCM (zera os histogramas)
                f.x[0] = 0;
            }
            // marcos da partida da baixa latencia (bloqueio11): cntpct, nucleo e valor de cada um (nao zera; `set_latency` zera)
            26 => {
                let t = crate::drivers::usb_audio::partida_text();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            25 => {
                let t = crate::drivers::transport_exp::texto();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            9 => {
                crate::drivers::usb_audio::RESET_EV.store(a[1] == 2 || a[1] == 4, core::sync::atomic::Ordering::Relaxed); // arg 2 = leve + anel de eventos 1 do zero
                crate::drivers::usb_audio::KICK_EP.store(a[1] == 3 || a[1] == 4, core::sync::atomic::Ordering::Relaxed); // arg 3/4 = endpoints em Running (campainha vazia) antes do start
                crate::drivers::usb_audio::RESTART_REQ.store(if a[1] == 1 { 1 } else { 2 }, core::sync::atomic::Ordering::Relaxed); // arg 1 = reset da porta; resto = reinicio leve
                f.x[0] = 0;
            }
            10 => {
                use core::sync::atomic::Ordering::Relaxed;
                let u = &crate::drivers::usb_audio::ACTIVE;
                let si = |i: usize| crate::drivers::usb_audio::START_INFO[i].load(Relaxed);
                let dg = |i: usize| crate::drivers::usb_audio::DIAG[i].load(Relaxed);
                let t = alloc::format!(
                    "reinicios_ok={} reinicios_falha={} ultimo_ms={} pendente={} ativo={} etapa={} espera_us={} fb_agora={} mf_agora={} mf_cap_db={} mf_out_db={} out_q={} cap_pend={} ev_pos={} fb0={} fb_primeiro={} mf_fb_ev1={} mf_out_ev1={} mf_cap_ev1={} dma_usado={} dma_total={} dma_reuso={} ini_ep={},{},{} ini_ev={},{} ini_aneis={},{},{},{},{},{} ag_ep={},{},{} ag_ev={},{} ag_pushed={} ag_done={} ag_slot={} freq={} t_fb_db={} t_cap_db={} t_out_db={} t_fb_ev1={} t_cap_ev1={} t_out_ev1={}",
                    crate::drivers::usb_audio::RESTART_OK.load(Relaxed),
                    crate::drivers::usb_audio::RESTART_FAIL.load(Relaxed),
                    crate::drivers::usb_audio::RESTART_MS.load(Relaxed),
                    crate::drivers::usb_audio::RESTART_REQ.load(Relaxed),
                    u.load(Relaxed),
                    crate::drivers::usb_audio::RESTART_STEP.load(Relaxed),
                    crate::drivers::usb_audio::RESTART_WAIT_US.load(Relaxed),
                    crate::drivers::usb_audio::FB_VALUE.load(Relaxed),
                    crate::drivers::usb_audio::mfindex(),
                    si(0), si(1), si(2), si(3), si(4), si(5), si(6), si(7), si(8), si(9),
                    crate::drivers::dma::stats().0,
                    crate::drivers::dma::stats().1,
                    crate::drivers::dma::stats().2,
                    dg(0), dg(1), dg(2), dg(3), dg(4), dg(5), dg(6), dg(7), dg(8), dg(9), dg(10), dg(11), dg(12), dg(13), dg(14), dg(15), dg(16), dg(17), dg(18),
                    crate::arch::timer::frequency(),
                    crate::drivers::usb_audio::ST_T[0].load(Relaxed), crate::drivers::usb_audio::ST_T[1].load(Relaxed), crate::drivers::usb_audio::ST_T[2].load(Relaxed),
                    crate::drivers::usb_audio::ST_T[3].load(Relaxed), crate::drivers::usb_audio::ST_T[4].load(Relaxed), crate::drivers::usb_audio::ST_T[5].load(Relaxed)
                );
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            // microbenchmark do WFE isolado (docs/PLANO_WFE_ISOLADO.md): 60 inicia (arg empacotado), 61 texto, 62 estado
            60 => f.x[0] = crate::drivers::wfe_iso::inicia(a[1] as u64),
            61 => {
                let t = crate::drivers::wfe_iso::texto();
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            62 => f.x[0] = crate::drivers::wfe_iso::estado() as u64,
            op @ 2..=5 => {
                let t = crate::drivers::audio_soak::text((op - 2) as u32);
                f.x[0] = copy_out(f, t.as_bytes(), a[1], a[2]);
            }
            _ => f.x[0] = ERR,
        },
        SYS_AUDIO_LAT => {
            if a[0] as u32 != 0 {
                crate::drivers::usb_audio::set_owner(crate::task::current_group()); // se este processo morrer, `owner_gone` volta ao modo normal
            }
            crate::drivers::usb_audio::set_latency(a[0] as u32);
            f.x[0] = 0;
        }
        SYS_AUDIO_READ => {
            let frames = a[1].min(4096);
            if !crate::drivers::usb_audio::cap_active() || a[0] % 4 != 0 || !user_ok(f, a[0], frames * 8, true) {
                f.x[0] = ERR;
                return frame;
            }
            let mut tmp = alloc::vec![0i32; frames * 2];
            let n = crate::drivers::usb_audio::cap_read(&mut tmp);
            // so leituras com dados: o app fica girando no `read` vazio e encheria o anel
            if n > 0 {
                crate::drivers::traco::rec(4, 0, n as u32, crate::drivers::usb_audio::cap_rd_pos() as u64, crate::drivers::usb_audio::cap_wr_pos() as u64);
                crate::drivers::usb_audio::esp_leitura(); // 1a leitura com dado por lote (bloqueio13: o mesmo carimbo em todos os bracos)
            }
            unsafe { core::ptr::copy_nonoverlapping(tmp.as_ptr(), a[0] as *mut i32, n * 2) };
            f.x[0] = n as u64;
        }
        #[cfg(not(feature = "exp_ablacao"))]
        SYS_AUDIO_INFO => f.x[0] = copy_out(f, crate::drivers::usb_audio::status().as_bytes(), a[0], a[1]),
        #[cfg(feature = "exp_ablacao")]
        SYS_AUDIO_INFO => {
            // EXPERIMENTAL: o texto do audio_info + a linha das variantes de ablacao (o kernel padrao fica com a linha original acima)
            let mut t = crate::drivers::usb_audio::status();
            t.push_str(&crate::drivers::usb_audio::exp_text());
            f.x[0] = copy_out(f, t.as_bytes(), a[0], a[1]);
        }
        SYS_SLEEP => return task::sleep(frame, a[0] as u64),
        SYS_WRITE => f.x[0] = sys_write(f, a[0], a[1]),
        // op 0 desliga o mudo, 1 liga (dono = o grupo que chamou), 2 fixa o contador de passos (a[1] = n atual, a[2] = N), 3 so le.
        // Devolve o contador atual (os filhos o avancam com `ulib::passo`).
        SYS_QUIET => {
            match a[0] {
                0 => console::set_quiet(0),
                1 => console::set_quiet(task::current_group()),
                2 => console::set_steps(a[1] as u32, a[2] as u32),
                _ => {}
            }
            f.x[0] = console::steps().0 as u64;
        }
        SYS_GETPID => f.x[0] = task::current_id(),
        SYS_UPTIME => f.x[0] = timer::uptime_us() / 1000,
        SYS_CPU => f.x[0] = crate::arch::core_id() as u64,
        SYS_READFILE => f.x[0] = sys_readfile(f, a[0], a[1], a[2], a[3]),
        SYS_READDIR => f.x[0] = sys_readdir(f, a[0], a[1], a[2], a[3]),
        SYS_SPAWN => f.x[0] = sys_spawn(f, a[0], a[1], a[2], a[3]),
        SYS_GETCHAR => f.x[0] = crate::input::pop().map_or(ERR, |c| c as u64),
        SYS_WAIT => {
            f.x[0] = match task::wait_status(a[0] as u64) {
                task::WaitStatus::Running => RUNNING,
                task::WaitStatus::Exited(code) => code as u64,
                task::WaitStatus::Unknown => ERR,
            }
        }
        SYS_PS => f.x[0] = copy_out(f, task::ps_text().as_bytes(), a[0], a[1]),
        SYS_KILL => f.x[0] = if task::kill(a[0] as u64) { 0 } else { ERR },
        SYS_REBOOT => {
            console::set_fg(0xFF, 0xD0, 0x60);
            crate::println!("\n[kernel] {}...", if a[0] == 1 { "desligando" } else { "reiniciando" });
            timer::delay_us(300_000);
            if a[0] == 2 {
                // modo 2 = reiniciar com o flag tryboot (A/B do update): o firmware le tryboot.txt neste proximo boot
                crate::println!("[kernel] tryboot: {}", if crate::drivers::mailbox::set_reboot_flags(1) { "flag ligado" } else { "o firmware recusou o flag" });
            }
            if a[0] == 1 { crate::board::poweroff() } else { crate::board::reboot() }
        }
        SYS_SYSINFO => f.x[0] = copy_out(f, sysinfo_text().as_bytes(), a[0], a[1]),
        SYS_USB_LIST => f.x[0] = copy_out(f, crate::drivers::usb::device_list().as_bytes(), a[0], a[1]),
        SYS_MIDI_READ => {
            // Valida o buffer ANTES de tirar os eventos da fila (senão se perderiam).
            if !user_ok(f, a[0], a[1], true) {
                f.x[0] = ERR;
                return frame;
            }
            let events = crate::drivers::usb_midi::take(a[1] / 4);
            let bytes: alloc::vec::Vec<u8> = events.iter().flatten().copied().collect();
            f.x[0] = copy_out(f, &bytes, a[0], a[1]);
        }
        SYS_DECK => f.x[0] = sys_deck(f, a),
        SYS_SCREEN => f.x[0] = sys_screen(f, a),
        SYS_DISPLAY => f.x[0] = sys_display(f),
        SYS_FS => f.x[0] = sys_fs(f),
        SYS_STATE => f.x[0] = sys_state(f),
        SYS_NIC => f.x[0] = sys_nic(f),
        SYS_LIB => f.x[0] = sys_lib(f),
        SYS_THREAD_SPAWN => f.x[0] = task::spawn_thread(a[0], a[1], a[2]).unwrap_or(ERR),
        SYS_THREAD_EXIT => return task::thread_exit(frame),
        SYS_STATS => f.x[0] = sys_stats(f),
        SYS_CORE_COUNT => {
            let mut v = [0u64; 16];
            {
                use crate::drivers::usb_audio as ua;
                use core::sync::atomic::Ordering::Relaxed;
                // [12]/[13] reservados (o instrumento da thread de audio saiu do E-prod, gestora 07:55): N/D
                v[12] = u64::MAX;
                v[13] = u64::MAX;
                v[14] = ua::LATE_JUMPS.load(Relaxed) as u64;
                v[15] = ua::LATE_DONE.load(Relaxed) as u64;
            }
            for c in 0..4 {
                v[c] = timer::TICKS_CORE.get(c).map_or(0, |x| x.load(core::sync::atomic::Ordering::Relaxed));
                v[4 + c] = crate::irq::IRQS_CORE.get(c).map_or(0, |x| x.load(core::sync::atomic::Ordering::Relaxed));
                v[8 + c] = crate::irq::SPURIOUS_CORE.get(c).map_or(0, |x| x.load(core::sync::atomic::Ordering::Relaxed));
            }
            let bytes = unsafe { core::slice::from_raw_parts(v.as_ptr() as *const u8, core::mem::size_of_val(&v)) };
            f.x[0] = copy_out(f, bytes, a[0], a[1]);
        }
        SYS_GFX => f.x[0] = sys_gfx(f),
        SYS_DMESG => {
            let text = console::log_tail(a[2].clamp(1, 100_000)); // ate o anel inteiro (klog); o shell pede 40
            // Se não couber, entrega o FIM do log (o mais recente).
            let from = text.len().saturating_sub(a[1]);
            f.x[0] = copy_out(f, &text[from..], a[0], a[1]);
        }
        SYS_MIDI_LIST => {
            let mut text = String::new();
            for (i, n) in crate::drivers::usb_midi::device_names().iter().enumerate() {
                text.push_str(&alloc::format!("{i}: {n}\n"));
            }
            f.x[0] = copy_out(f, text.as_bytes(), a[0], a[1]);
        }
        _ => f.x[0] = ERR,
    }
    frame
}

/// Nunca confie em ponteiros do usuário: a faixa precisa estar mapeada no
/// espaço dele (senão o próprio kernel daria falha de página) e, se o kernel
/// vai escrever, precisa ser gravável.
fn user_ok(f: &TrapFrame, ptr: usize, len: usize, write: bool) -> bool {
    !f.from_user() || task::with_current_space(|s| s.is_some_and(|s| s.check_range(ptr, len, write)))
}

fn user_str(f: &TrapFrame, ptr: usize, len: usize) -> Option<String> {
    if len > MAX_PATH || !user_ok(f, ptr, len, false) {
        return None;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
    core::str::from_utf8(bytes).ok().map(String::from)
}

/// Copia `data` para o buffer do usuário. Retorna quantos bytes copiou.
fn copy_out(f: &TrapFrame, data: &[u8], buf: usize, buflen: usize) -> u64 {
    let n = data.len().min(buflen);
    if !user_ok(f, buf, n, true) {
        return ERR;
    }
    unsafe { core::ptr::copy_nonoverlapping(data.as_ptr(), buf as *mut u8, n) };
    n as u64
}

fn sys_write(f: &TrapFrame, ptr: usize, len: usize) -> u64 {
    let len = len.min(4096);
    if !user_ok(f, ptr, len, false) {
        return ERR;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
    // Linha de progresso de um filho (`ulib::passo`): comeca com 0x1E; passa pelo mudo e vira `n/N texto` (ou so o texto sem plano).
    if bytes.first() == Some(&0x1E) {
        console::print_step(core::str::from_utf8(&bytes[1..]).unwrap_or("").trim_end());
        return len as u64;
    }
    if console::quiet_drops(task::current_group()) {
        return len as u64;
    }
    let text = core::str::from_utf8(bytes).unwrap_or("<texto invalido>");
    console::print_user(format_args!("{text}"));
    len as u64
}

fn sys_readfile(f: &TrapFrame, path: usize, len: usize, buf: usize, buflen: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    // Valida o destino ANTES de ler do cartão e lê só o que cabe no buffer.
    let Ok(size) = fs::file_size(&path) else { return ERR };
    let want = buflen.min(size).min(fs::MAX_FILE_BYTES);
    if !user_ok(f, buf, want, true) {
        return ERR;
    }
    match fs::read_file_prefix(&path, want) {
        Ok(data) => copy_out(f, &data, buf, buflen),
        Err(_) => ERR,
    }
}

fn sys_readdir(f: &TrapFrame, path: usize, len: usize, buf: usize, buflen: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    let Ok(entries) = fs::list_dir_runnable(&path) else { return ERR };
    let mut text = String::new();
    for e in entries {
        text.push_str(&e.name);
        text.push_str(if e.is_dir { "/\n" } else { "\n" });
    }
    copy_out(f, text.as_bytes(), buf, buflen)
}

fn sys_spawn(f: &TrapFrame, path: usize, len: usize, args: usize, args_len: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    let args = if args_len == 0 { String::new() } else { user_str(f, args, args_len).unwrap_or_default() };
    let Ok(image) = fs::read_file_limited(&path, fs::MAX_EXEC_BYTES) else { return ERR };
    let name = path.rsplit('/').next().unwrap_or("?").to_ascii_lowercase();
    task::spawn_user(&name, &image, args.as_bytes()).unwrap_or(ERR)
}

/// Syscall `deck`: a = [op, arg, ptr, len] (veja SYS_DECK).
fn sys_deck(f: &TrapFrame, a: [usize; 4]) -> u64 {
    use crate::drivers::deck_d6 as deck;
    match a[0] {
        0 => deck::present() as u64,
        1 => {
            deck::clear();
            0
        }
        2 => {
            let (pos, ptr, len) = (a[1], a[2], a[3]);
            // Valida o buffer do usuário antes de ler (uma imagem JPEG tem poucos KiB).
            if pos >= 15 || len == 0 || len > 0xFFFF || !user_ok(f, ptr, len, false) {
                return ERR;
            }
            let data = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            if deck::image(pos, data) { 0 } else { ERR }
        }
        3 => {
            deck::commit();
            0
        }
        4 => {
            deck::brightness(a[1].min(100) as u8);
            0
        }
        5 => deck::pop_event().map_or(ERR, |(pos, pressed)| pos as u64 | (pressed as u64) << 8),
        6 => deck::tx_pending() as u64,
        _ => ERR,
    }
}

/// Syscall `screen`: a = [op, ptr, len, _] (veja SYS_SCREEN).
fn sys_screen(f: &TrapFrame, a: [usize; 4]) -> u64 {
    use crate::screenshot as shot;
    match a[0] {
        0 => if shot::snapshot() { 0 } else { ERR },
        1 => if shot::restore() { 0 } else { ERR },
        2 => shot::size().map_or(ERR, |(w, h)| w as u64 | (h as u64) << 16),
        3 => shot::begin().map_or(ERR, |total| total as u64),
        4 => match shot::step() {
            Ok((done, total)) => (done * 100 / total.max(1)) as u64,
            Err(_) => ERR,
        },
        5 => shot::finish().map_or(ERR, |n| n as u64),
        6 => copy_out(f, shot::last_error().as_bytes(), a[1], a[2]),
        _ => ERR,
    }
}

/// Syscall `display`: o segundo monitor (veja SYS_DISPLAY).
fn sys_display(f: &TrapFrame) -> u64 {
    let x = f.x;
    let rgb = |c: u64| (((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8);
    match x[0] {
        0 => console::with_framebuffer2(|_| 1).unwrap_or(0),
        1 => console::with_framebuffer2(|fb| fb.width as u64 | (fb.height as u64) << 16).unwrap_or(ERR),
        2 => console::with_framebuffer2(|fb| {
            let (r, g, b) = rgb(x[1]);
            let c = x[2];
            fb.fill_rect((c & 0xFFFF) as u32, ((c >> 16) & 0xFFFF) as u32, ((c >> 32) & 0xFFFF) as u32, ((c >> 48) & 0xFFFF) as u32, fb.color(r, g, b));
            0
        })
        .unwrap_or(ERR),
        3 => {
            let (y0, w) = ((x[1] & 0xFFFF) as u32, ((x[1] >> 16) & 0xFFFF) as usize);
            let (ptr, len) = (x[2] as usize, (x[3] as usize).min(1 << 24));
            if w == 0 || !user_ok(f, ptr, len, false) {
                return ERR;
            }
            let src = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            console::with_framebuffer2(|fb| {
                for (i, row) in src.chunks_exact(w * 4).enumerate() {
                    let y = y0 + i as u32;
                    if y >= fb.height {
                        break;
                    }
                    for px in 0..w.min(fb.width as usize) {
                        let p = &row[px * 4..px * 4 + 4]; // B, G, R, X
                        fb.put_pixel(px as u32, y, fb.color(p[2], p[1], p[0]));
                    }
                }
                0
            })
            .unwrap_or(ERR)
        }
        4 => {
            let (ptr, len) = (x[1] as usize, x[2] as usize);
            if len > 512 || !user_ok(f, ptr, len, false) {
                return ERR;
            }
            let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            let Ok(text) = core::str::from_utf8(bytes) else { return ERR };
            let (px, py, scale) = ((x[3] & 0xFFFF) as u32, ((x[3] >> 16) & 0xFFFF) as u32, ((x[3] >> 32) & 0xFFFF) as u32);
            console::with_framebuffer2(|fb| {
                let (fr, fg, fbl) = rgb(x[4]);
                let (br, bg, bb) = rgb(x[5]);
                console::draw_text(fb, px, py, scale.max(1), text, fb.color(fr, fg, fbl), fb.color(br, bg, bb));
                0
            })
            .unwrap_or(ERR)
        }
        _ => ERR,
    }
}

/// Marca de build para os testes de atualizacao real (docs/UPDATE.md): `LEANOS_MARCA=real1` no ambiente do build. Vazia = kernel normal.
/// Aparece na linha `Marca` do sysinfo. A marca `ruim` simula um kernel que sobe mas NAO confirma o A/B (nao roda o `ab-boot`).
pub const MARCA: &str = match option_env!("LEANOS_MARCA") {
    Some(m) => m,
    None => "",
};

/// Texto do comando `info`.
fn sysinfo_text() -> String {
    use crate::{arch, board, drivers, mm, smp};
    let secs = timer::uptime_us() / 1_000_000;
    let (free, total) = mm::frame::stats();
    let (heap_used, heap_free) = mm::heap::stats();
    alloc::format!(
        "Placa     : {}\nCPU       : {} ({} cores ativos)\nUptime    : {:02}:{:02}:{:02}\n\
         RAM       : {} MiB livres de {} MiB\nHeap      : {} KiB usados, {} KiB livres\n\
         Threads   : {}\nTeclados  : {}\nArquivos  : {}\nFirmware  : {}\nTryboot   : {}\nBootargs  : {}\nMarca     : {}\n\
         Ticks/nuc : {}\nIRQs/nuc  : {}\nEspurias  : {}\n",
        board::NAME,
        arch::cpu_name(),
        smp::online(),
        secs / 3600,
        secs / 60 % 60,
        secs % 60,
        (free * mm::PAGE_SIZE) >> 20,
        (total * mm::PAGE_SIZE) >> 20,
        heap_used >> 10,
        heap_free >> 10,
        task::count(),
        drivers::usb::keyboard_count(),
        fs::resumo(),
        firmware_health(),
        if mm::memmap::tryboot() { "sim (este boot leu tryboot.txt)" } else { "nao" },
        mm::memmap::bootargs(),
        MARCA,
        por_nucleo(&timer::TICKS_CORE),
        por_nucleo(&crate::irq::IRQS_CORE),
        por_nucleo(&crate::irq::SPURIOUS_CORE),
    )
}

/// "c0=N c1=N c2=N c3=N" de um contador por nucleo (so leitura; diagnostico do nucleo46).
fn por_nucleo(v: &[core::sync::atomic::AtomicU64]) -> String {
    let mut s = String::new();
    for (i, c) in v.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&alloc::format!("c{i}={}", c.load(core::sync::atomic::Ordering::Relaxed)));
    }
    s
}

/// Saude da placa segundo o firmware: temperatura, clock do ARM medido e flags de
/// estrangulamento (subtensao, limite de frequencia, limite termico).
fn firmware_health() -> String {
    use crate::drivers::mailbox as mb;
    let temp = mb::temperature_millic().map_or(String::from("?"), |m| alloc::format!("{}.{} C", m / 1000, m % 1000 / 100));
    let clk = mb::arm_clock_measured().map_or(String::from("?"), |h| alloc::format!("{} MHz", h / 1_000_000));
    let thr = match mb::throttled() {
        None => String::from("?"),
        Some(0) => String::from("nenhum"),
        Some(f) => {
            let names = [
                (0, "SUBTENSAO agora"),
                (1, "freq limitada agora"),
                (2, "estrangulado agora"),
                (3, "limite termico agora"),
                (16, "subtensao ja ocorreu"),
                (17, "freq limitada ja ocorreu"),
                (18, "estrangulamento ja ocorreu"),
                (19, "limite termico ja ocorreu"),
            ];
            let list: alloc::vec::Vec<&str> = names.iter().filter(|(bit, _)| f >> bit & 1 == 1).map(|&(_, n)| n).collect();
            alloc::format!("{:#x} ({})", f, list.join(", "))
        }
    };
    alloc::format!("{temp}, ARM medido {clk}, estrangulamento {thr}")
}

static FS_ERROR: crate::sync::SpinLock<&'static str> = crate::sync::SpinLock::new("");

/// Syscall `fs` (veja SYS_FS).
fn sys_fs(f: &TrapFrame) -> u64 {
    let x = f.x;
    let fail = |e: &'static str| {
        FS_ERROR.lock(|m| *m = e);
        ERR
    };
    let done = |r: Result<(), &'static str>| match r {
        Ok(()) => 0,
        Err(e) => fail(e),
    };
    let (p1, p2) = (user_str(f, x[1] as usize, x[2] as usize), user_str(f, x[3] as usize, x[4] as usize));
    match x[0] {
        0 => match p1 {
            Some(p) => done(fs::mkdir(&p)),
            None => fail("caminho invalido"),
        },
        1 => match p1 {
            Some(p) => done(fs::remove(&p)),
            None => fail("caminho invalido"),
        },
        2 | 3 => match (p1, p2) {
            (Some(a), Some(b)) => done(if x[0] == 2 { fs::rename(&a, &b) } else { fs::copy_file(&a, &b) }),
            _ => fail("caminho invalido"),
        },
        4 | 5 => {
            // Com caminho (x1,x2): o volume desse caminho ("/dados/..." = exFAT); sem, a FAT32 de boot.
            let uso = if x[2] > 0 {
                match p1 {
                    Some(p) => fs::usage_kib_at(&p),
                    None => Err("caminho invalido"),
                }
            } else {
                fs::usage_kib()
            };
            match uso {
                Ok((free, total)) => if x[0] == 4 { free } else { total },
                Err(e) => fail(e),
            }
        }
        6 => {
            let Some(path) = p1 else { return fail("caminho invalido") };
            match fs::list_dir(&path) {
                Ok(entries) => {
                    let mut text = String::new();
                    for e in entries {
                        text.push_str(&alloc::format!("{}{}\t{}\n", e.name, if e.is_dir { "/" } else { "" }, e.size));
                    }
                    copy_out(f, text.as_bytes(), x[3] as usize, x[4] as usize)
                }
                Err(e) => fail(e),
            }
        }
        7 => {
            let msg = FS_ERROR.lock(|m| *m);
            copy_out(f, msg.as_bytes(), x[1] as usize, x[2] as usize)
        }
        9 => {
            let (ptr, len) = (x[3] as usize, x[4] as usize);
            match p1 {
                Some(p) if len <= 60 * 1024 && user_ok(f, ptr, len, false) => {
                    let data = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
                    done(fs::write_file(&p, data))
                }
                _ => fail("caminho ou dados invalidos"),
            }
        }
        8 => match p1 {
            Some(p) => match fs::stat(&p) {
                Ok((size, dir)) => size as u64 | if dir { 1 << 60 } else { 0 },
                Err(e) => fail(e),
            },
            None => fail("caminho invalido"),
        },
        12 => match p1 {
            Some(p) => done(fs::create_begin_path(task::current_id(), &p, x[3])),
            None => fail("caminho invalido"),
        },
        13 => {
            let (ptr, len) = (x[1] as usize, x[2] as usize);
            if !user_ok(f, ptr, len, false) {
                return fail("buffer invalido");
            }
            let data = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            match fs::create_write(task::current_id(), data) {
                Ok(n) => n,
                Err(e) => fail(e),
            }
        }
        14 => match fs::create_finish(task::current_id()) {
            Ok(_) => 0,
            Err(e) => fail(e),
        },
        15 => {
            fs::create_abort(task::current_id());
            0
        }
        16 => {
            // sdinfo(buffer x1, tamanho x2, modo x3): texto `chave=valor` do cartão (veja fs::sd_texto).
            let texto = fs::sd_texto(x[3]);
            copy_out(f, texto.as_bytes(), x[1] as usize, x[2] as usize)
        }
        11 => match p1 {
            Some(p) => match fs::stat64(&p) {
                Ok((size, dir)) => (size & ((1 << 60) - 1)) | if dir { 1 << 60 } else { 0 },
                Err(e) => fail(e),
            },
            None => fail("caminho invalido"),
        },
        10 => {
            let Some(p) = p1 else { return fail("caminho invalido") };
            let (buf, len, off) = (x[3] as usize, x[4] as usize, x[5]);
            if !user_ok(f, buf, len, true) {
                return fail("buffer invalido");
            }
            // Em pedaços de 32 KiB (um cluster): cada um segura o barramento por poucos ms e o heap
            // do kernel (32 MiB) nunca recebe o arquivo inteiro.
            let mut feito = 0usize;
            while feito < len {
                let n = (len - feito).min(32 * 1024);
                let mut tmp = alloc::vec![0u8; n];
                match fs::read_at(&p, off + feito as u64, &mut tmp) {
                    Ok(0) => break,
                    Ok(k) => {
                        if copy_out(f, &tmp[..k], buf + feito, len - feito) == ERR {
                            return fail("buffer invalido");
                        }
                        feito += k;
                        if k < n {
                            break;
                        }
                    }
                    Err(e) => return if feito > 0 { feito as u64 } else { fail(e) },
                }
            }
            feito as u64
        }
        _ => ERR,
    }
}

/// Syscall `state` (veja SYS_STATE).
fn sys_state(f: &TrapFrame) -> u64 {
    let (op, ptr, len) = (f.x[0], f.x[1] as usize, f.x[2] as usize);
    let name = task::current_name();
    match op {
        0 => match crate::state::get(&name) {
            Some(data) if data.len() <= len => copy_out(f, &data, ptr, len),
            _ => ERR,
        },
        1 => {
            if len > crate::state::MAX_BLOB || !user_ok(f, ptr, len, false) {
                return ERR;
            }
            let data = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            if crate::state::put(&name, data) { 0 } else { ERR }
        }
        2 => {
            crate::state::clear(&name);
            0
        }
        3 => crate::state::persist().map_or(ERR, |n| n as u64),
        4 => crate::clock::now(),
        5 => {
            crate::clock::set(f.x[1] as u64);
            0
        }
        // 6: o processo `pid` (x1; 0 = nenhum) passa a ser o de primeiro plano: Ctrl+C / Ctrl+\ o matam (veja input.rs)
        6 => {
            crate::input::set_foreground(f.x[1] as u64);
            0
        }
        _ => ERR,
    }
}

/// Syscall `plugin` (veja SYS_PLUGIN).
fn sys_plugin(f: &TrapFrame) -> u64 {
    let (ptr, len, base) = (f.x[0] as usize, f.x[1] as usize, f.x[2] as usize);
    let Some(path) = user_str(f, ptr, len) else { return ERR };
    // Nomes em minusculas e com caixa exata, como o resto do sistema de arquivos.
    if !path.starts_with("/plugins/") || path.contains("..") {
        crate::println!("[plugin] {path}: so /plugins/<nome>.plg");
        return ERR;
    }
    let image = match crate::fs::read_file(&path) {
        Ok(i) => i,
        Err(_) => {
            crate::println!("[plugin] {path}: nao encontrado");
            return ERR;
        }
    };
    let r = task::with_current_space(|space| match space {
        Some(space) => crate::task::elf::load_module(&image, space, base),
        None => Err("so programas de usuario"),
    });
    match r {
        Ok(entry) => entry as u64,
        Err(e) => {
            crate::println!("[plugin] {path}: {e}");
            ERR
        }
    }
}

/// Syscall `lib` (veja SYS_LIB).
fn sys_lib(f: &TrapFrame) -> u64 {
    let (op, ptr, len) = (f.x[0], f.x[1] as usize, f.x[2] as usize);
    let Some(name) = user_str(f, ptr, len) else { return ERR };
    if op != 0 || name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return ERR;
    }
    let r = task::with_current_space(|space| match space {
        Some(space) => crate::shlib::attach(space, &name),
        None => Err("so programas de usuario"),
    });
    match r {
        Ok(entry) => entry as u64,
        Err(e) => {
            crate::println!("[shlib] {name}: {e}");
            ERR
        }
    }
}

/// Syscall `gfx` (veja SYS_GFX).
fn sys_gfx(f: &TrapFrame) -> u64 {
    let x = f.x;
    let pid = task::current_group();
    match x[0] {
        0 => crate::gfx::enter(pid).map_or(ERR, |(w, h)| w as u64 | (h as u64) << 16),
        1 => {
            crate::gfx::leave(pid);
            0
        }
        2 => {
            let (y, width) = ((x[1] & 0xFFFF) as u32, ((x[1] >> 16) & 0xFFFF) as usize);
            let (ptr, count) = (x[2] as usize, (x[3] as usize).min(1 << 23));
            if !crate::gfx::is_owner(pid) || width == 0 || ptr % 4 != 0 || !user_ok(f, ptr, count * 4, false) {
                return ERR;
            }
            let px = unsafe { core::slice::from_raw_parts(ptr as *const u32, count) };
            crate::gfx::blit(y, width, px);
            0
        }
        4 => {
            let (rx, ry, rw, rh) = ((x[1] & 0xFFFF) as u32, ((x[1] >> 16) & 0xFFFF) as u32, ((x[1] >> 32) & 0xFFFF) as usize, ((x[1] >> 48) & 0xFFFF) as usize);
            let (ptr, stride, count) = (x[2] as usize, x[3] as usize, x[4] as usize);
            if !crate::gfx::is_owner(pid) || rw == 0 || rh == 0 || stride < rw || ptr % 4 != 0 {
                return ERR;
            }
            let need = (rh - 1) * stride + rw;
            if need > count || need > 1 << 24 || !user_ok(f, ptr, need * 4, false) {
                return ERR;
            }
            let px = unsafe { core::slice::from_raw_parts(ptr as *const u32, need) };
            crate::gfx::blit_rect(rx, ry, rw, rh, stride, px);
            0
        }
        3 => {
            if !crate::gfx::is_owner(pid) {
                return ERR;
            }
            let c = x[2];
            crate::gfx::fill((c & 0xFFFF) as u32, ((c >> 16) & 0xFFFF) as u32, ((c >> 32) & 0xFFFF) as u32, ((c >> 48) & 0xFFFF) as u32, x[1] as u32);
            0
        }
        _ => ERR,
    }
}

/// Syscall `nic` (veja SYS_NIC).
fn sys_nic(f: &TrapFrame) -> u64 {
    use crate::net;
    let x = f.x;
    let pid = task::current_id();
    match x[0] {
        0 => if net::open(pid) { 0 } else { ERR },
        1 => {
            net::close(pid);
            0
        }
        2 => match net::info() {
            Some(t) => copy_out(f, t.as_bytes(), x[1] as usize, x[2] as usize),
            None => ERR,
        },
        3 => {
            // buffer estatico (docs/UPDATE_VAZAO.md, 12): antes era `vec![0u8; len]` a CADA chamada, mesmo sem quadro (heap + zeragem + libera
            // por volta do laco de rede do app). A ordem de travas e sempre RX_TMP -> NIC; o copy_out e so um memcpy de <= 1536 B ja validado.
            static RX_TMP: crate::sync::SpinLock<[u8; 2048]> = crate::sync::SpinLock::new([0; 2048]);
            let len = (x[2] as usize).min(2048);
            RX_TMP.lock(|buf| match net::recv(pid, &mut buf[..len]) {
                Some(Some(n)) => copy_out(f, &buf[..n], x[1] as usize, len),
                Some(None) => 0,
                None => ERR,
            })
        }
        4 => {
            let (p, l) = (x[1] as usize, (x[2] as usize).min(2048));
            if !user_ok(f, p, l, false) {
                return ERR;
            }
            let frame = unsafe { core::slice::from_raw_parts(p as *const u8, l) };
            if net::send(pid, frame) { 0 } else { ERR }
        }
        5 => net::rp1_read(x[1] as usize).map_or(ERR, |v| v as u64),
        6 => if net::rp1_write(x[1] as usize, x[2] as u32) { 0 } else { ERR },
        _ => ERR,
    }
}

/// Leituras do firmware guardadas por 500 ms (cada leitura é uma conversa com o mailbox).
static FW_CACHE: crate::sync::SpinLock<(u64, [u64; 3])> = crate::sync::SpinLock::new((0, [u64::MAX; 3]));

fn firmware_numbers() -> [u64; 3] {
    use crate::drivers::mailbox as mb;
    let now = timer::uptime_us() / 1000;
    FW_CACHE.lock(|c| {
        if c.0 == 0 || now.saturating_sub(c.0) > 500 {
            let v = |o: Option<u32>| o.map_or(u64::MAX, |x| x as u64);
            *c = (now.max(1), [v(mb::temperature_millic()), v(mb::arm_clock_measured()), v(mb::throttled())]);
        }
        c.1
    })
}

/// Syscall `stats` (veja SYS_STATS).
fn sys_stats(f: &TrapFrame) -> u64 {
    let (ptr, len) = (f.x[0] as usize, f.x[1] as usize);
    let idle = task::idle_ticks();
    let (free, total) = crate::mm::frame::stats();
    let (heap_used, heap_free) = crate::mm::heap::stats();
    let fw = firmware_numbers();
    let kib = |pages: usize| (pages * crate::mm::PAGE_SIZE >> 10) as u64;
    let v: [u64; 16] = [
        timer::uptime_us() / 1000,
        idle[0],
        idle[1],
        idle[2],
        idle[3],
        crate::smp::online() as u64,
        fw[0],
        fw[1],
        fw[2],
        kib(free),
        kib(total),
        (heap_used >> 10) as u64,
        (heap_free >> 10) as u64,
        task::count() as u64,
        timer::TICK_HZ,
        0,
    ];
    let bytes = unsafe { core::slice::from_raw_parts(v.as_ptr() as *const u8, core::mem::size_of_val(&v)) };
    copy_out(f, bytes, ptr, len)
}
