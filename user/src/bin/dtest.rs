//! dtest: roteiro de testes do /dados (exFAT) no Pi, no formato de docs/TESTES.md. Roda sozinho e escreve
//! `<pasta>/resultado.txt` (primeira linha `RESULTADO dados OK|FALHA|PARCIAL passou/total`, depois `OK nome`,
//! `FALHA nome: o que se viu` e `INFO nome: valor`).
//!
//! Uso: `dtest [pasta] [mb]`. Sem argumento usa `/dados/testes/dados` e 2 MiB no teste de velocidade; o
//! `/testes/dados/teste.sh` chama `dtest $1`. Antes dele o script faz as partes do SHELL (mkdir aninhado,
//! `>>`, cp/mv/rm, write) em `<pasta>/sh/`; o dtest confere o resultado e faz o resto: gravação em etapas (`Writer`),
//! leitura por faixa, comparação byte a byte, df, nomes com caixa diferente, pasta com muitos arquivos, velocidade.
//!
//! O app tem de estar numa tecla do estúdio para ir ao cartão (regra do projeto). Sem o /dados montado só imprime.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write;
use ulib::fs::{self, Reader, Writer};
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};
use ulib::{print, println};

ulib::entry!(main);

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}

const BUF: usize = 64 * 1024;
static DADOS: Big<[u8; BUF]> = Big(UnsafeCell::new([0; BUF]));
static SAIDA: Big<Saida> = Big(UnsafeCell::new(Saida { b: [0; 12288], n: 0, ok: 0, total: 0 }));
static FINAL: Big<[u8; 14000]> = Big(UnsafeCell::new([0; 14000]));

/// Linhas do resultado (e contagem de passou/total).
struct Saida {
    b: [u8; 12288],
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
    /// Uma verificação: conta no total; `Err(detalhe)` vira FALHA.
    fn confere(&mut self, nome: &str, r: Result<(), Text<96>>) {
        self.total += 1;
        match r {
            Ok(()) => {
                self.ok += 1;
                let _ = writeln!(self, "OK {nome}");
                ulib::logln!("OK {nome}");
            }
            Err(d) => {
                let _ = writeln!(self, "FALHA {nome}: {}", d.as_str());
                ulib::logln!("FALHA {nome}: {}", d.as_str());
            }
        }
    }
    fn info(&mut self, nome: &str, valor: core::fmt::Arguments) {
        let _ = writeln!(self, "INFO {nome}: {valor}");
        ulib::logln!("INFO {nome}: {valor}");
    }
}

fn msg(args: core::fmt::Arguments) -> Text<96> {
    let mut t = Text::<96>::new();
    let _ = t.write_fmt(args);
    t
}

fn ve(c: bool, falha: &str) -> Result<(), Text<96>> {
    if c { Ok(()) } else { Err(msg(format_args!("{falha}"))) }
}

/// Byte `off` do padrão `seed` (barato e sem repetir em ciclos curtos).
fn pad(off: u64, seed: u8) -> u8 {
    (off as u8).wrapping_mul(7).wrapping_add((off >> 8) as u8 ^ seed)
}

fn preenche(buf: &mut [u8], off: u64, seed: u8) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = pad(off + i as u64, seed);
    }
}

/// Grava `tam` bytes do padrão em etapas, com blocos de `bloco` bytes.
fn grava_etapas(path: &str, seed: u8, tam: u64, bloco: usize) -> Result<(), Text<96>> {
    let buf = unsafe { &mut *DADOS.0.get() };
    let mut w = Writer::begin(path, tam).ok_or_else(|| msg(format_args!("Writer::begin falhou")))?;
    let mut off = 0u64;
    while off < tam {
        let n = (tam - off).min(bloco.min(BUF) as u64) as usize;
        preenche(&mut buf[..n], off, seed);
        if !w.write(&buf[..n]) {
            return Err(msg(format_args!("write falhou em {off}")));
        }
        off += n as u64;
    }
    if w.finish() { Ok(()) } else { Err(msg(format_args!("finish falhou"))) }
}

/// Lê o arquivo em pedaços de `chunk` bytes e confere o padrão (e o tamanho).
fn confere_padrao(path: &str, seed: u8, tam: u64, chunk: usize) -> Result<(), Text<96>> {
    let buf = unsafe { &mut *DADOS.0.get() };
    let mut r = Reader::open(path).ok_or_else(|| msg(format_args!("nao abriu {path}")))?;
    if r.size() != tam {
        return Err(msg(format_args!("tamanho {} em vez de {tam}", r.size())));
    }
    let mut off = 0u64;
    while off < tam {
        let n = (tam - off).min(chunk.min(BUF) as u64) as usize;
        let lido = r.read(&mut buf[..n]).ok_or_else(|| msg(format_args!("leitura falhou em {off}")))?;
        if lido == 0 {
            return Err(msg(format_args!("fim antes do tempo em {off}")));
        }
        for (i, &b) in buf[..lido].iter().enumerate() {
            if b != pad(off + i as u64, seed) {
                return Err(msg(format_args!("byte {} difere", off + i as u64)));
            }
        }
        off += lido as u64;
    }
    Ok(())
}

/// Conteúdo de um arquivo pequeno (até 64 KiB) num buffer estático.
fn le_pequeno(path: &str) -> Option<&'static [u8]> {
    let buf = unsafe { &mut *DADOS.0.get() };
    let mut r = Reader::open(path)?;
    let n = r.read(&mut buf[..])?;
    if r.size() as usize != n {
        return None;
    }
    Some(&buf[..n])
}

fn caminho(base: &str, nome: &str) -> Text<96> {
    let mut t = Text::<96>::new();
    let _ = write!(t, "{base}/{nome}");
    t
}

fn mib_s(bytes: u64, tk: u64) -> (u64, u64) {
    if tk == 0 {
        return (0, 0);
    }
    let x = bytes as u128 * tick_freq() as u128 * 100 / tk as u128 / (1 << 20);
    ((x / 100) as u64, (x % 100) as u64)
}

fn main() {
    let t_ini = ticks();
    let args = ulib::args().trim();
    let mut it = args.split_whitespace();
    let pasta = it.next().unwrap_or("/dados/testes/dados");
    let mb: u64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(2).clamp(1, 64);
    let s = unsafe { &mut *SAIDA.0.get() };

    // ------------------------------------------------------------------ o volume
    let montado = matches!(fs::stat64("/dados"), Some((_, true)));
    s.confere("dados_montado", ve(montado, "/dados nao e uma pasta (exFAT nao montou)"));
    if montado {
        let _ = fs::mkdir(pasta); // normalmente o /testes.sh já criou
        let tmp = caminho(pasta, "tmp");
        limpa_tmp(tmp.as_str()); // idempotente: sobras de uma execução interrompida não atrapalham
        let _ = fs::mkdir(tmp.as_str());
        corpo(s, pasta, tmp.as_str(), mb);
    }
    // Resultado do rdbench (o teste.sh roda `rdbench gerar 4 <pasta>/rdbench.txt` antes): incorporado aqui.
    if montado {
        let rp = caminho(pasta, "rdbench.txt");
        match le_pequeno(rp.as_str()) {
            Some(txt) => {
                let texto = core::str::from_utf8(txt).unwrap_or("");
                let falha = texto.lines().any(|l| l.contains("FALHA"));
                s.confere("rdbench", ve(!falha && texto.contains("aleatorio"), "o rdbench registrou FALHA ou nao terminou (veja rdbench.txt)"));
                for l in texto.lines().filter(|l| l.contains("MiB/s") || l.contains("aleatorio") || l.contains("conferido")) {
                    s.info("rdbench", format_args!("{}", l.trim()));
                }
            }
            None => {
                let _ = writeln!(s, "MANUAL rdbench: falta {} (ponha o app Leitura/rdbench numa tecla do estudio; o teste.sh roda 'rdbench gerar')", rp.as_str());
            }
        }
    }
    let seg = ms(ticks() - t_ini);
    s.info("duracao", format_args!("{seg} ms"));
    let mut pac = [0u8; 256];
    if let Some(n) = ulib::read_file("/pacote.txt", &mut pac) {
        let t = core::str::from_utf8(&pac[..n]).unwrap_or("?");
        s.info("pacote", format_args!("{}", t.lines().next().unwrap_or("")));
    }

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
    let _ = writeln!(cab, "RESULTADO dados {estado} {}/{}", s.ok, s.total);
    let n1 = cab.len();
    final_[..n1].copy_from_slice(cab.as_bytes());
    final_[n1..n1 + s.n].copy_from_slice(&s.b[..s.n]);
    let dest = caminho(pasta, "resultado.txt");
    if montado {
        let ok = fs::write(dest.as_str(), &final_[..n1 + s.n]);
        println!("{} {}", if ok { "gravado" } else { "FALHA ao gravar" }, dest.as_str());
    }
    print!("{}", cab.as_str());
}

fn ms(tk: u64) -> u64 {
    tk * 1000 / tick_freq()
}

/// Apaga o que um `dtest` anterior (interrompido) pode ter deixado em `<pasta>/tmp`. Não falha se não existir.
fn limpa_tmp(tmp: &str) {
    if fs::stat64(tmp).is_none() {
        return;
    }
    for nome in [
        "pequeno.bin", "etapas.bin", "aborta.bin", "incompleto.bin", "demais.bin", "copia.bin", "movido.bin",
        "Caixa.txt", "caixa.txt", "velocidade.bin", "m1.txt", "m2.txt", "mf.txt", "mp/x.txt",
    ] {
        let p = caminho(tmp, nome);
        let _ = fs::remove(p.as_str());
    }
    let mut longo = Text::<96>::new();
    let _ = write!(longo, "{tmp}/");
    for _ in 0..60 {
        let _ = longo.write_char('n');
    }
    let _ = longo.write_str(".txt");
    let _ = fs::remove(longo.as_str());
    for i in 0..60u32 {
        let mut n = Text::<96>::new();
        let _ = write!(n, "{tmp}/muitos/arquivo-com-nome-comprido-{i:03}.txt");
        let _ = fs::remove(n.as_str());
    }
    for dir in ["muitos", "cheia/f.txt", "cheia", "mp"] {
        let p = caminho(tmp, dir);
        let _ = fs::remove(p.as_str());
    }
    let _ = fs::remove(tmp);
}

fn corpo(s: &mut Saida, pasta: &str, tmp: &str, mb: u64) {
    // ------------------------------------------------------------------ o que o SHELL deixou em <pasta>/sh
    let sh = caminho(pasta, "sh");
    let existe = fs::stat64(sh.as_str()).is_some();
    if existe {
        let p = caminho(sh.as_str(), "c.txt");
        s.confere("sh_cp_mv", ve(le_pequeno(p.as_str()) == Some(b"primeira\nsegunda\nterceira\n"), "c.txt (echo > , >> , cp, mv) nao tem o conteudo esperado"));
        let p = caminho(sh.as_str(), "a.txt");
        s.confere("sh_rm", ve(fs::stat64(p.as_str()).is_none(), "a.txt deveria ter sido removido"));
        let p = caminho(sh.as_str(), "b.txt");
        s.confere("sh_mv_origem_some", ve(fs::stat64(p.as_str()).is_none(), "b.txt deveria ter sumido no mv"));
        let p = caminho(sh.as_str(), "w.txt");
        let w = le_pequeno(p.as_str());
        // `write ARQ texto` do shell grava o texto com uma quebra de linha no fim.
        s.confere("sh_write", ve(w == Some(b"texto via write\n"), "w.txt nao tem 'texto via write' + quebra de linha"));
        let p = caminho(sh.as_str(), "fundo/mais/f.txt");
        s.confere("sh_mkdir_aninhado", ve(le_pequeno(p.as_str()) == Some(b"x\n"), "fundo/mais/f.txt ausente ou diferente"));
        // Idempotência: só estes quatro nomes podem existir em sh/ (o teste.sh apaga a pasta antes de começar).
        let mut lista = [0u8; 512];
        let mut extras = Text::<96>::new();
        let mut n_itens = 0;
        if let Some(t) = fs::list(sh.as_str(), &mut lista) {
            for linha in t.lines() {
                let nome = linha.split('\t').next().unwrap_or("").trim_end_matches('/');
                n_itens += 1;
                if !matches!(nome, "c.txt" | "w.txt" | "fundo" | "cresce.txt") {
                    let _ = write!(extras, " {nome}");
                }
            }
        }
        s.confere("sh_sem_sobras", ve(extras.is_empty() && n_itens == 4, if extras.is_empty() { "faltam itens em sh/" } else { extras.as_str() }));
        let p = caminho(sh.as_str(), "cresce.txt");
        let cresce = le_pequeno(p.as_str());
        let bom = cresce.map_or(false, |c| {
            let mut esperado = Text::<32>::new();
            c.split(|&b| b == b'\n').filter(|l| !l.is_empty()).enumerate().all(|(i, l)| {
                esperado.clear();
                let _ = write!(esperado, "linha-{}", i + 1);
                l == esperado.as_bytes()
            }) && c.iter().filter(|&&b| b == b'\n').count() == 20
        });
        s.confere("sh_anexar_20_linhas", ve(bom, "cresce.txt (>> 20 vezes) nao tem as 20 linhas em ordem"));
    } else {
        s.confere("sh_pasta", Err(msg(format_args!("{} nao existe: o teste.sh nao rodou antes do dtest", sh.as_str()))));
    }

    // ------------------------------------------------------------------ df
    let (l0, t0) = (fs::free_kib_at("/dados"), fs::total_kib_at("/dados"));
    match (l0, t0) {
        (Some(l), Some(t)) => {
            s.confere("df_dados", ve(t > 0 && l <= t, "livre > total ou total 0"));
            s.info("df_dados", format_args!("{} KiB livres de {} KiB", l, t));
        }
        _ => s.confere("df_dados", Err(msg(format_args!("free_kib_at/total_kib_at falhou")))),
    }
    match (fs::free_kib_at("/"), fs::total_kib_at("/")) {
        (Some(l), Some(t)) => s.info("df_raiz", format_args!("{} KiB livres de {} KiB (FAT de boot)", l, t)),
        _ => s.info("df_raiz", format_args!("indisponivel")),
    }

    // ------------------------------------------------------------------ gravar/ler/comparar (60 KiB, op write)
    let a = caminho(tmp, "pequeno.bin");
    let buf = unsafe { &mut *DADOS.0.get() };
    preenche(&mut buf[..40_000], 0, 1);
    let gravou = fs::write(a.as_str(), &buf[..40_000]);
    s.confere("write_40k", ve(gravou, "ulib::fs::write falhou"));
    s.confere("leitura_de_volta_40k", confere_padrao(a.as_str(), 1, 40_000, 4096));

    // ------------------------------------------------------------------ gravação em etapas (Writer)
    let g = caminho(tmp, "etapas.bin");
    let livre_antes = fs::free_kib_at("/dados").unwrap_or(0);
    s.confere("etapas_300k_blocos_7000", grava_etapas(g.as_str(), 2, 300_000, 7000));
    s.confere("etapas_tamanho", ve(fs::stat64(g.as_str()).map(|x| x.0) == Some(300_000), "stat64 != 300000"));
    for (chunk, nome) in [(4096usize, "4096"), (65536, "65536"), (33_333, "33333")] {
        let mut n = Text::<40>::new();
        let _ = write!(n, "etapas_le_com_pedidos_de_{nome}");
        s.confere(n.as_str(), confere_padrao(g.as_str(), 2, 300_000, chunk));
    }
    // Leitura por faixa em pontos de borda.
    let mut faixa_ok = true;
    let mut detalhe = Text::<96>::new();
    for &(off, len) in &[(0u64, 1usize), (32_767, 2), (32_768, 4096), (299_999, 10), (123_457, 1000)] {
        let n = fs::read_at(g.as_str(), off, &mut buf[..len]);
        let esperado = (300_000u64.saturating_sub(off)).min(len as u64) as usize;
        if n != Some(esperado) || !buf[..esperado].iter().enumerate().all(|(i, &b)| b == pad(off + i as u64, 2)) {
            faixa_ok = false;
            let _ = write!(detalhe, "read_at({off},{len}) -> {n:?}");
            break;
        }
    }
    s.confere("leitura_por_faixa_bordas", ve(faixa_ok, detalhe.as_str()));
    s.confere("leitura_alem_do_fim", ve(fs::read_at(g.as_str(), 300_000, &mut buf[..16]) == Some(0), "read_at no fim deveria dar 0"));
    // Desistir devolve o espaço; incompleto não publica; não sobrescreve.
    let ab = caminho(tmp, "aborta.bin");
    let usado = fs::free_kib_at("/dados").unwrap_or(0);
    let mut w = Writer::begin(ab.as_str(), 100_000);
    let reservou = fs::free_kib_at("/dados").unwrap_or(0) < usado;
    if let Some(w) = w.as_mut() {
        preenche(&mut buf[..50_000], 0, 3);
        let _ = w.write(&buf[..50_000]);
    }
    if let Some(w) = w {
        w.abort();
    }
    s.confere("etapas_reserva_e_desiste", ve(reservou && fs::free_kib_at("/dados").unwrap_or(0) == usado && fs::stat64(ab.as_str()).is_none(), "abort nao devolveu o espaco ou deixou arquivo"));
    let inc = caminho(tmp, "incompleto.bin");
    let ok_inc = match Writer::begin(inc.as_str(), 10_000) {
        Some(mut w) => {
            let _ = w.write(&buf[..5000]);
            !w.finish() && fs::stat64(inc.as_str()).is_none()
        }
        None => false,
    };
    s.confere("etapas_incompleto_nao_publica", ve(ok_inc, "finish de arquivo incompleto deveria falhar e nada aparecer"));
    s.confere("etapas_nao_sobrescreve", ve(Writer::begin(g.as_str(), 10).is_none(), "begin num arquivo existente deveria falhar"));
    let demais = caminho(tmp, "demais.bin");
    let ok_demais = match Writer::begin(demais.as_str(), 100) {
        Some(mut w) => !w.write(&buf[..200]) && fs::stat64(demais.as_str()).is_none(),
        None => false,
    };
    s.confere("etapas_dados_alem_do_tamanho", ve(ok_demais, "escrever mais que o declarado deveria falhar e descartar"));
    let livre_fim = fs::free_kib_at("/dados").unwrap_or(0);
    s.info("etapas_espaco", format_args!("livre {livre_antes} KiB antes, {livre_fim} KiB depois (inclui os 300 KB mantidos)"));

    // ------------------------------------------------------------------ cp / mv / rm pela ulib
    let cp = caminho(tmp, "copia.bin");
    s.confere("cp_300k", ve(fs::copy(g.as_str(), cp.as_str()) && confere_padrao(cp.as_str(), 2, 300_000, 65536).is_ok(), "copia diferente ou falhou"));
    let mv = caminho(tmp, "movido.bin");
    s.confere("mv", ve(fs::rename(cp.as_str(), mv.as_str()) && fs::stat64(cp.as_str()).is_none() && confere_padrao(mv.as_str(), 2, 300_000, 65536).is_ok(), "rename falhou ou o conteudo mudou"));
    s.confere("rm", ve(fs::remove(mv.as_str()) && fs::stat64(mv.as_str()).is_none(), "remove falhou"));
    // mv sobre um destino que já existe (como no Unix): arquivo sobre arquivo substitui; pasta em um dos lados é erro.
    let (m1, m2) = (caminho(tmp, "m1.txt"), caminho(tmp, "m2.txt"));
    let ok_mv = fs::write(m1.as_str(), b"origem") && fs::write(m2.as_str(), b"destino-antigo") && fs::rename(m1.as_str(), m2.as_str()) && le_pequeno(m2.as_str()) == Some(b"origem") && fs::stat64(m1.as_str()).is_none();
    s.confere("mv_sobrescreve_arquivo", ve(ok_mv, "mv de arquivo sobre arquivo existente deveria substituir o destino"));
    let (mf, mp) = (caminho(tmp, "mf.txt"), caminho(tmp, "mp"));
    let ok_dir = fs::write(mf.as_str(), b"f") && fs::mkdir(mp.as_str()) && !fs::rename(mf.as_str(), mp.as_str()) && fs::stat64(mf.as_str()).is_some() && matches!(fs::stat64(mp.as_str()), Some((_, true)));
    s.confere("mv_sobre_pasta_erra", ve(ok_dir, "mv de arquivo sobre pasta deveria falhar sem mudar nada"));
    let _ = fs::remove(m2.as_str());
    let _ = fs::remove(mf.as_str());
    let _ = fs::remove(mp.as_str());
    s.info("df_apos_rm", format_args!("{} KiB livres", fs::free_kib_at("/dados").unwrap_or(0)));

    // ------------------------------------------------------------------ nomes: caixa e comprimento
    let ma = caminho(tmp, "Caixa.txt");
    let mi = caminho(tmp, "caixa.txt");
    let ok_caixa = fs::write(ma.as_str(), b"MAIUSCULA") && fs::write(mi.as_str(), b"minuscula") && le_pequeno(ma.as_str()) == Some(b"MAIUSCULA") && le_pequeno(mi.as_str()) == Some(b"minuscula");
    s.confere("caixa_conta", ve(ok_caixa, "Caixa.txt e caixa.txt deveriam ser arquivos diferentes"));
    let mut longo = Text::<96>::new();
    let _ = write!(longo, "{tmp}/");
    for _ in 0..60 {
        let _ = longo.write_char('n');
    }
    let _ = longo.write_str(".txt");
    s.confere("nome_longo", ve(fs::write(longo.as_str(), b"longo") && le_pequeno(longo.as_str()) == Some(b"longo"), "nome longo (65 caracteres) falhou"));

    // ------------------------------------------------------------------ pasta com muitos arquivos (a pasta cresce)
    let muitos = caminho(tmp, "muitos");
    let mut ok_muitos = fs::mkdir(muitos.as_str());
    let mut feitos = 0;
    for i in 0..60u32 {
        let mut n = Text::<96>::new();
        let _ = write!(n, "{}/arquivo-com-nome-comprido-{i:03}.txt", muitos.as_str());
        if !fs::write(n.as_str(), b"x") {
            ok_muitos = false;
            break;
        }
        feitos += 1;
    }
    let mut lista = [0u8; 2048];
    let contados = fs::list(muitos.as_str(), &mut lista).map_or(0, |t| t.lines().count());
    // O buffer de 2 KiB comporta ~45 nomes desta pasta: confere só que lista e que nenhum arquivo falhou.
    s.confere("pasta_com_60_arquivos", ve(ok_muitos && feitos == 60 && contados >= 40, "criar 60 arquivos ou listar falhou"));
    let mut removidos = 0;
    for i in 0..60u32 {
        let mut n = Text::<96>::new();
        let _ = write!(n, "{}/arquivo-com-nome-comprido-{i:03}.txt", muitos.as_str());
        if fs::remove(n.as_str()) {
            removidos += 1;
        }
    }
    s.confere("remove_60_e_pasta", ve(removidos == 60 && fs::remove(muitos.as_str()) && fs::stat64(muitos.as_str()).is_none(), "remover os arquivos e a pasta falhou"));
    s.confere("pasta_nao_vazia_nao_apaga", {
        let d = caminho(tmp, "cheia");
        let f = caminho(d.as_str(), "f.txt");
        let r = fs::mkdir(d.as_str()) && fs::write(f.as_str(), b"1") && !fs::remove(d.as_str());
        let _ = fs::remove(f.as_str());
        let _ = fs::remove(d.as_str());
        ve(r, "remover pasta com arquivo deveria falhar")
    });

    // ------------------------------------------------------------------ velocidade (escrita e leitura de `mb` MiB)
    let vel = caminho(tmp, "velocidade.bin");
    let tam = mb << 20;
    let t0 = ticks();
    let r = grava_etapas(vel.as_str(), 5, tam, 64 * 1024);
    let tw = ticks() - t0;
    s.confere("velocidade_grava", r);
    let (i, c) = mib_s(tam, tw);
    s.info("velocidade_escrita", format_args!("{i}.{c:02} MiB/s ({mb} MiB em {} ms, blocos de 64 KiB)", ms(tw)));
    let t0 = ticks();
    let r = confere_padrao(vel.as_str(), 5, tam, 64 * 1024);
    let tr = ticks() - t0;
    s.confere("velocidade_le_e_confere", r);
    let (i, c) = mib_s(tam, tr);
    s.info("velocidade_leitura", format_args!("{i}.{c:02} MiB/s ({mb} MiB em {} ms, pedidos de 64 KiB, com conferencia)", ms(tr)));

    // ------------------------------------------------------------------ limpeza do que este teste criou
    for nome in ["pequeno.bin", "etapas.bin", "Caixa.txt", "caixa.txt", "velocidade.bin"] {
        let p = caminho(tmp, nome);
        let _ = fs::remove(p.as_str());
    }
    let _ = fs::remove(longo.as_str());
    let _ = fs::remove(tmp);
    s.confere("limpeza", ve(fs::stat64(tmp).is_none(), "sobrou a pasta tmp (algum arquivo de teste nao foi removido)"));
}
