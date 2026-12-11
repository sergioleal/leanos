//! cartao: identifica o cartão SD e mede o desempenho dele (docs/TESTES.md, roteiro `cartao`; docs/STORE.md).
//!
//! Uso: `cartao [pasta] [mb]` (padrão `/dados/testes/cartao`, 8 MiB por teste). Escreve `<pasta>/resultado.txt`
//! (`RESULTADO cartao OK|FALHA|PARCIAL passou/total`, depois `OK`/`FALHA`/`INFO`), mais `identificacao.txt` (texto
//! completo do driver: CID, CSD, OCR, SCR, SD Status, consulta CMD6) e `driver.txt` (tempo por comando).
//!
//! O que registra:
//! * IDENTIFICAÇÃO lida pelo driver SDHCI: fabricante, produto, revisão, série, data, capacidade, OCR/tensão, versão do SD,
//!   classes (speed C, UHS U, video V, application A1/A2), clock e largura do barramento em uso, o que o CMD6 diz que o
//!   cartão aceita (só consulta: NÃO troca de modo) e a linha `INFO cartao_modelo:`.
//! * VELOCIDADE no /dados (exFAT): escrita e leitura sequencial com pedidos de 4 KiB, 64 KiB e 1 MiB; leitura aleatória de 4 KiB
//!   (média, P99, pior); no kernel: CMD17/CMD24 isolados e escrita de 4 KiB aleatória (média/P99/pior) e a FAT de boot.
//! * CPU: o driver é PIO (a CPU fica presa durante a transferência): ms de CPU por MiB e % do tempo dentro do driver.
//! * PICO de bloqueio (maior chamada contínua ao cartão, com IRQs desligadas: causa pausas no áudio) e erros do driver.
//! * COMPARAÇÃO com o cartão antigo (constantes `ANTIGO_*`).
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::{Display, Write};
use ulib::fs::{self, Reader, Writer};
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};
use ulib::{print, println};

ulib::entry!(main);

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}

const BUF: usize = 1 << 20;
static DADOS: Big<[u8; BUF]> = Big(UnsafeCell::new([0; BUF]));
static TEXTO: Big<[u8; 4096]> = Big(UnsafeCell::new([0; 4096]));
static TEXTO2: Big<[u8; 4096]> = Big(UnsafeCell::new([0; 4096]));
static MICRO: Big<[u8; 4096]> = Big(UnsafeCell::new([0; 4096]));
static AMOSTRAS: Big<[u64; 256]> = Big(UnsafeCell::new([0; 256]));
static SAIDA: Big<Saida> = Big(UnsafeCell::new(Saida { b: [0; 14000], n: 0, ok: 0, total: 0 }));
static FINAL: Big<[u8; 15000]> = Big(UnsafeCell::new([0; 15000]));

/// Referência: o cartão ANTIGO (medido no Pi 500, pacote #0042, roteiro `dados`). MiB/s x100 e microssegundos.
const ANTIGO_NOME: &str = "cartao antigo (FAT32+exFAT 29,5 GB)";
const ANTIGO_LE_4K: u64 = 814;
const ANTIGO_LE_64K: u64 = 1074;
const ANTIGO_LE_1M: u64 = 1061;
const ANTIGO_ESCREVE_64K: u64 = 758;
const ANTIGO_ALEATORIA_MEDIA_US: u64 = 577;
const ANTIGO_ALEATORIA_PIOR_US: u64 = 926;

struct Saida {
    b: [u8; 14000],
    n: usize,
    ok: u32,
    total: u32,
}

impl Write for Saida {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}

impl Saida {
    fn confere(&mut self, nome: &str, ok: bool, falha: &str) {
        self.total += 1;
        if ok {
            self.ok += 1;
            let _ = writeln!(self, "OK {nome}");
            ulib::logln!("OK {nome}");
        } else {
            let _ = writeln!(self, "FALHA {nome}: {falha}");
            ulib::logln!("FALHA {nome}: {falha}");
        }
    }
    fn info(&mut self, nome: &str, valor: core::fmt::Arguments) {
        let _ = writeln!(self, "INFO {nome}: {valor}");
        println!("INFO {nome}: {valor}");
    }
}

/// Um número x100 escrito como "i.cc".
struct X100(u64);
impl Display for X100 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// MiB/s x100.
fn mib_s(bytes: u64, tk: u64) -> u64 {
    if tk == 0 {
        return 0;
    }
    (bytes as u128 * tick_freq() as u128 * 100 / tk as u128 / (1 << 20)) as u64
}

fn us(tk: u64) -> u64 {
    tk * 1_000_000 / tick_freq()
}

/// Valor de `chave=valor` num texto do driver.
fn valor<'a>(texto: &'a str, chave: &str) -> Option<&'a str> {
    texto.lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == chave).map(|(_, v)| v))
}

fn numero(texto: &str, chave: &str) -> u64 {
    valor(texto, chave).and_then(|v| v.split_whitespace().next()).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// Texto do driver (modo `modo` do sdinfo) no buffer `b`.
fn sd(modo: u64, b: &'static Big<[u8; 4096]>) -> &'static str {
    let buf = unsafe { &mut *b.0.get() };
    fs::sdinfo(modo, &mut buf[..]).unwrap_or("")
}

/// Tempo (us) que o driver passou dentro de comandos até agora (desde o zera).
fn ocupado() -> u64 {
    numero(sd(1, &TEXTO2), "ocupado_us")
}

/// Byte `off` do padrão (período 256: o buffer de teste é o mesmo para todo bloco).
fn pad(off: u64) -> u8 {
    (off as u8) ^ 0x5A
}

fn ganho(novo: u64, antigo: u64, menor_melhor: bool) -> i64 {
    if antigo == 0 {
        return 0;
    }
    let (n, a) = (novo as i64, antigo as i64);
    if menor_melhor { (a - n) * 100 / a } else { (n - a) * 100 / a }
}

fn caminho(base: &str, nome: &str) -> Text<96> {
    let mut t = Text::<96>::new();
    let _ = write!(t, "{base}/{nome}");
    t
}

/// Resultado de uma fase de transferência.
struct Fase {
    mib_s_x100: u64,
    ms: u64,
    cpu_pct: u64,
    cpu_ms_por_mib: u64,
}

fn fase(bytes: u64, tk: u64, ocupado_us: u64) -> Fase {
    let wall = us(tk).max(1);
    let mib = (bytes >> 20).max(1);
    Fase { mib_s_x100: mib_s(bytes, tk), ms: wall / 1000, cpu_pct: ocupado_us * 100 / wall, cpu_ms_por_mib: ocupado_us / 1000 / mib }
}

fn main() {
    let t_ini = ticks();
    let mut it = ulib::args().split_whitespace();
    let pasta = it.next().unwrap_or("/dados/testes/cartao");
    let mb: u64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(8).clamp(1, 64);
    let s = unsafe { &mut *SAIDA.0.get() };
    let montado = matches!(fs::stat64("/dados"), Some((_, true)));
    if montado {
        let _ = fs::mkdir("/dados/testes");
        let _ = fs::mkdir(pasta);
    }

    // ------------------------------------------------------------------ identificação
    let ident = sd(0, &TEXTO);
    let fab = valor(ident, "cid_fabricante").unwrap_or("?");
    let prod = valor(ident, "cid_produto").unwrap_or("?");
    let rev = valor(ident, "cid_revisao").unwrap_or("?");
    let serie = valor(ident, "cid_serie").unwrap_or("?");
    let cap = numero(ident, "csd_capacidade_mib");
    s.confere("cartao_identificado", !ident.is_empty() && valor(ident, "cid_fabricante_id").is_some() && cap > 0, "o driver nao devolveu CID/CSD");
    let classes = {
        let mut c = Text::<80>::new();
        for k in ["status_speed_class", "status_uhs_speed_grade", "status_video_class", "status_app_perf_class"] {
            let v = valor(ident, k).unwrap_or("?");
            let curto = v.split_whitespace().next().unwrap_or(v);
            let _ = write!(c, "{curto} ");
        }
        c
    };
    // A linha que a tabela do painel mostra.
    let mut capt = Text::<24>::new();
    if cap >= 1024 {
        let _ = write!(capt, "{}.{} GiB", cap / 1024, cap * 10 / 1024 % 10);
    } else {
        let _ = write!(capt, "{cap} MiB");
    }
    s.info("cartao_modelo", format_args!("{fab} {prod} rev {rev} ({}, serie {serie}) classes {}", capt.as_str(), classes.as_str().trim_end()));
    for l in ident.lines() {
        if let Some((k, v)) = l.split_once('=') {
            if !k.ends_with("_bruto") && !k.ends_with("_bruto_hex") {
                let mut n = Text::<48>::new();
                let _ = write!(n, "sd_{k}");
                s.info(n.as_str(), format_args!("{v}"));
            }
        }
    }
    if montado {
        let _ = fs::write(caminho(pasta, "identificacao.txt").as_str(), ident.as_bytes());
    }
    let _ = sd(2, &TEXTO2); // zera as estatísticas: as medidas abaixo começam do zero

    // ------------------------------------------------------------------ velocidade no /dados
    let (mut escreve_64k, mut le_4k, mut le_64k, mut le_1m) = (0u64, 0u64, 0u64, 0u64);
    let (mut alea_media, mut alea_pior) = (0u64, 0u64);
    if montado {
        let buf = unsafe { &mut *DADOS.0.get() };
        for (i, b) in buf.iter_mut().enumerate() {
            *b = pad(i as u64);
        }
        let tam = mb << 20;
        let ultimo = caminho(pasta, "teste.bin");
        let _ = fs::remove(ultimo.as_str());
        // ---- escrita sequencial com blocos do app de 4 KiB, 64 KiB e 1 MiB
        for &bloco in &[4096usize, 65536, 1 << 20] {
            let p = caminho(pasta, "w.bin");
            let _ = fs::remove(p.as_str());
            let b0 = ocupado();
            let t0 = ticks();
            let ok = match Writer::begin(p.as_str(), tam) {
                Some(mut w) => {
                    let mut off = 0u64;
                    let mut bem = true;
                    while off < tam {
                        let n = (tam - off).min(bloco as u64) as usize;
                        if !w.write(&buf[..n]) {
                            bem = false;
                            break;
                        }
                        off += n as u64;
                    }
                    bem && w.finish()
                }
                None => false,
            };
            let tk = ticks() - t0;
            let f = fase(tam, tk, ocupado().saturating_sub(b0));
            let mut nome = Text::<40>::new();
            let _ = write!(nome, "escrita_seq_{}k", bloco >> 10);
            s.confere(nome.as_str(), ok && fs::stat64(p.as_str()).map(|x| x.0) == Some(tam), "gravacao em etapas falhou");
            s.info(nome.as_str(), format_args!("{} MiB/s ({} MiB em {} ms; CPU no driver {}%, {} ms de CPU por MiB)", X100(f.mib_s_x100), mb, f.ms, f.cpu_pct, f.cpu_ms_por_mib));
            if bloco == 65536 {
                escreve_64k = f.mib_s_x100;
            }
            if bloco == 1 << 20 {
                let _ = fs::remove(ultimo.as_str());
                let _ = fs::rename(p.as_str(), ultimo.as_str());
            } else {
                let _ = fs::remove(p.as_str());
            }
        }
        // ---- leitura sequencial com pedidos de 4 KiB, 64 KiB e 1 MiB (o último arquivo escrito)
        if let Some(mut r) = Reader::open(ultimo.as_str()) {
            for &bloco in &[4096usize, 65536, 1 << 20] {
                r.seek(0);
                let b0 = ocupado();
                let t0 = ticks();
                let mut lido = 0u64;
                while lido < tam {
                    let n = (tam - lido).min(bloco as u64) as usize;
                    match r.read(&mut buf[..n]) {
                        Some(0) | None => break,
                        Some(k) => lido += k as u64,
                    }
                }
                let tk = ticks() - t0;
                let f = fase(lido, tk, ocupado().saturating_sub(b0));
                let mut nome = Text::<40>::new();
                let _ = write!(nome, "leitura_seq_{}k", bloco >> 10);
                s.confere(nome.as_str(), lido == tam, "a leitura parou antes do fim");
                s.info(nome.as_str(), format_args!("{} MiB/s ({} MiB em {} ms; CPU no driver {}%, {} ms de CPU por MiB)", X100(f.mib_s_x100), mb, f.ms, f.cpu_pct, f.cpu_ms_por_mib));
                match bloco {
                    4096 => le_4k = f.mib_s_x100,
                    65536 => le_64k = f.mib_s_x100,
                    _ => le_1m = f.mib_s_x100,
                }
            }
            // conteúdo: lê de novo (sem cronometrar) e confere o padrão byte a byte
            r.seek(0);
            let mut off = 0u64;
            let mut diferentes = 0u64;
            while off < tam {
                let n = (tam - off).min(BUF as u64) as usize;
                match r.read(&mut buf[..n]) {
                    Some(k) if k > 0 => {
                        diferentes += buf[..k].iter().enumerate().filter(|&(i, &b)| b != pad(off + i as u64)).count() as u64;
                        off += k as u64;
                    }
                    _ => break,
                }
            }
            s.confere("conteudo_conferido", off == tam && diferentes == 0, "o que foi lido difere do que foi gravado");
            // ---- leitura aleatória de 4 KiB (256 leituras): média, P99 e pior caso
            let amostras = unsafe { &mut *AMOSTRAS.0.get() };
            let mut x = 0x2545_F491_4F6C_DD1Du64;
            let mut feitas = 0usize;
            for a in amostras.iter_mut() {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let off = (x % (tam - 4096)) & !4095;
                let t0 = ticks();
                let ok = r.read_exact_at(off, &mut buf[..4096]);
                *a = us(ticks() - t0);
                if !ok {
                    break;
                }
                feitas += 1;
            }
            s.confere("leitura_aleatoria_4k", feitas == 256, "uma leitura aleatoria falhou");
            let v = &mut amostras[..feitas.max(1)];
            // ordenação por inserção (256 valores)
            for i in 1..v.len() {
                let k = v[i];
                let mut j = i;
                while j > 0 && v[j - 1] > k {
                    v[j] = v[j - 1];
                    j -= 1;
                }
                v[j] = k;
            }
            let soma: u64 = v.iter().sum();
            alea_media = soma / v.len() as u64;
            alea_pior = v[v.len() - 1];
            let p99 = v[((v.len() * 99).div_ceil(100)).saturating_sub(1).min(v.len() - 1)];
            s.info("leitura_aleatoria_4k", format_args!("{} leituras: media {alea_media} us, P50 {} us, P99 {p99} us, pior {alea_pior} us", v.len(), v[v.len() / 2]));
        } else {
            s.confere("abrir_teste", false, "nao abriu o arquivo de teste gravado");
        }
        let _ = fs::remove(ultimo.as_str());
        let p = caminho(pasta, "w.bin");
        let _ = fs::remove(p.as_str());
    } else {
        s.confere("dados_montado", false, "/dados nao e uma pasta: sem teste de velocidade no exFAT");
    }

    // ------------------------------------------------------------------ comandos isolados e FAT de boot (no kernel)
    let micro = {
        let buf = unsafe { &mut *MICRO.0.get() };
        fs::sdinfo(3, &mut buf[..]).unwrap_or("")
    };
    let falhas_micro = micro.lines().filter(|l| l.contains("_erro=")).count();
    s.confere("microbench_kernel", !micro.is_empty() && falhas_micro == 0, "o microbench do kernel registrou erro (veja driver.txt)");
    for l in micro.lines() {
        if let Some((k, v)) = l.split_once('=') {
            let mut n = Text::<48>::new();
            let _ = write!(n, "micro_{k}");
            s.info(n.as_str(), format_args!("{v}"));
        }
    }
    s.info("latencia_comando_isolado", format_args!("CMD17 (ler 1 setor) media {} us, P99 {} us, pior {} us; CMD24 (gravar 1 setor) media {} us, P99 {} us, pior {} us",
        numero(micro, "cmd17_media_us"), numero(micro, "cmd17_p99_us"), numero(micro, "cmd17_max_us"),
        numero(micro, "cmd24_media_us"), numero(micro, "cmd24_p99_us"), numero(micro, "cmd24_max_us")));
    s.info("escrita_aleatoria_4k", format_args!("media {} us, P99 {} us, pior {} us", numero(micro, "escrita_4k_aleatoria_media_us"), numero(micro, "escrita_4k_aleatoria_p99_us"), numero(micro, "escrita_4k_aleatoria_max_us")));
    s.confere("fat_conteudo", valor(micro, "fat_conteudo") == Some("conferido"), "a FAT de boot devolveu dados diferentes do gravado (ou o teste nao rodou)");
    let _ = if montado { fs::write(caminho(pasta, "microbench.txt").as_str(), micro.as_bytes()) } else { false };

    // ------------------------------------------------------------------ pico de bloqueio e erros do driver
    let drv = sd(1, &TEXTO2);
    if montado {
        let _ = fs::write(caminho(pasta, "driver.txt").as_str(), drv.as_bytes());
    }
    let pico = numero(drv, "pico_bloqueio_us");
    let erros = numero(drv, "erros");
    s.info("pico_bloqueio_cpu", format_args!("{pico} us (maior chamada continua ao cartao, IRQs desligadas; cmd17 max {} us, cmd18 max {} us, cmd24 max {} us, cmd25 max {} us)",
        numero(drv, "cmd17_max_us"), numero(drv, "cmd18_max_us"), numero(drv, "cmd24_max_us"), numero(drv, "cmd25_max_us")));
    s.info("comandos_com_erro", format_args!("{erros} (retentativas: 0, o driver nao retenta)"));
    s.confere("driver_sem_erros", erros == 0, "o driver SD devolveu erro em algum comando");

    // ------------------------------------------------------------------ comparação com o cartão antigo
    s.info("comparacao_referencia", format_args!("{ANTIGO_NOME}: leitura seq 4K {} / 64K {} / 1M {} MiB/s, escrita 64K {} MiB/s, aleatoria 4K media {ANTIGO_ALEATORIA_MEDIA_US} us pior {ANTIGO_ALEATORIA_PIOR_US} us",
        X100(ANTIGO_LE_4K), X100(ANTIGO_LE_64K), X100(ANTIGO_LE_1M), X100(ANTIGO_ESCREVE_64K)));
    for (nome, novo, antigo, menor) in [
        ("leitura_seq_4k", le_4k, ANTIGO_LE_4K, false),
        ("leitura_seq_64k", le_64k, ANTIGO_LE_64K, false),
        ("leitura_seq_1m", le_1m, ANTIGO_LE_1M, false),
        ("escrita_seq_64k", escreve_64k, ANTIGO_ESCREVE_64K, false),
        ("leitura_aleatoria_media_us", alea_media, ANTIGO_ALEATORIA_MEDIA_US, true),
        ("leitura_aleatoria_pior_us", alea_pior, ANTIGO_ALEATORIA_PIOR_US, true),
    ] {
        let g = ganho(novo, antigo, menor);
        let mut n = Text::<48>::new();
        let _ = write!(n, "comparacao_{nome}");
        // Positivo = o cartão novo é melhor (mais MiB/s, ou menos microssegundos); negativo = pior.
        let (rotulo, pct) = if g >= 0 { ("ganho +", g) } else { ("perda ", -g) };
        if menor {
            s.info(n.as_str(), format_args!("novo {novo} us, antigo {antigo} us, {rotulo}{pct}%"));
        } else {
            s.info(n.as_str(), format_args!("novo {} MiB/s, antigo {} MiB/s, {rotulo}{pct}%", X100(novo), X100(antigo)));
        }
    }

    // ------------------------------------------------------------------ o que o cartão aceitaria (nada disto é ligado)
    let cmd6 = valor(ident, "cmd6_grupo1_suporta").unwrap_or("?");
    s.info("cmd6_suporte", format_args!("{cmd6}"));
    if cmd6.contains("high-speed") {
        let teorico = (le_64k * 2).min(2380);
        s.info("ganho_teorico_50mhz", format_args!("o cartao aceita high-speed: 50 MHz em 4 bits dobraria o teto do barramento (de {} para ~{} MiB/s, limite de 23.8 MiB/s do 4 bits a 50 MHz); com polling a CPU continua 100% presa; DMA/ADMA liberaria a CPU. NAO implementado (decisao do usuario).", X100(le_64k), X100(teorico)));
    }
    s.info("ganho_teorico_uhs", format_args!("SDR50/SDR104/DDR50 (UHS-I, ate ~104 MB/s no SDR104) exigem trocar o sinal para 1.8 V (CMD11 + regulador da controladora); o driver fica em 3.3 V. NAO implementado."));
    s.info("duracao", format_args!("{} ms", us(ticks() - t_ini) / 1000));

    // ------------------------------------------------------------------ resultado.txt (RESULTADO primeiro)
    let final_ = unsafe { &mut *FINAL.0.get() };
    let estado = if s.total > 0 && s.ok == s.total {
        "OK"
    } else if s.ok == 0 {
        "FALHA"
    } else {
        "PARCIAL"
    };
    let mut cab = Text::<64>::new();
    let _ = writeln!(cab, "RESULTADO cartao {estado} {}/{}", s.ok, s.total);
    let n1 = cab.len();
    final_[..n1].copy_from_slice(cab.as_bytes());
    final_[n1..n1 + s.n].copy_from_slice(&s.b[..s.n]);
    if montado {
        let dest = caminho(pasta, "resultado.txt");
        let ok = fs::write(dest.as_str(), &final_[..n1 + s.n]);
        println!("{} {}", if ok { "gravado" } else { "FALHA ao gravar" }, dest.as_str());
    }
    print!("{}", cab.as_str());
}
