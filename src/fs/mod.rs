//! Sistema de arquivos: liga o driver do cartão SD ao FAT32 e oferece uma
//! API simples (ler arquivo, listar diretório, criar arquivo novo) para o kernel
//! e as syscalls.
//!
//! Por enquanto o acesso é serializado por uma trava global e o driver faz
//! polling com as IRQs desligadas: simples, mas trava o core durante a leitura.
//! Por isso criar um arquivo grande é feito em etapas (cada uma grava até 64 KiB).
//! Melhorias futuras: DMA + interrupção, cache de blocos, apagar e sobrescrever.

pub mod fat32;
pub mod initramfs;

use crate::board;
use crate::drivers::sdhci::{SdError, Sdhci};
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::storage::SdRaw;
use alloc::string::ToString;
use fat32::{DirEntry, Fat32};
use leanos_store::Error as StoreError;
use leanos_store::block::BlockDev;
use leanos_store::exfat::{ExFat, NovoArquivo};

/// Qualquer coisa que leia e grave blocos de 512 bytes (cartão SD, ramdisk, USB...).
pub trait BlockDevice {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError>;
    /// Grava `data` (múltiplo de 512 bytes) a partir do bloco `lba`.
    fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError>;
}

/// Trava do barramento SD: a controladora faz polling e não aguenta dois acessos ao mesmo tempo.
/// O FAT32 (via `BlockDevice for Sdhci`) e o armazenamento cru (`storage`) passam por ela.
/// Ordem de travas: FS -> SD_BUS (nunca o contrário).
pub static SD_BUS: SpinLock<()> = SpinLock::new(());

/// Segunda cópia do identificador da controladora (para o `storage`; é só base/rca, sem estado).
pub static SD_HANDLE: SpinLock<Option<Sdhci>> = SpinLock::new(None);

impl BlockDevice for Sdhci {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
        SD_BUS.lock(|_| self.read_block(lba, buf))
    }
    fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError> {
        SD_BUS.lock(|_| self.write_blocks(lba, data))
    }
}

static FS: SpinLock<Option<Fat32<Sdhci>>> = SpinLock::new(None);

// ------------------------------------------------------------------ /DADOS (exFAT)
//
// A segunda partição do cartão (exFAT, o resto do cartão, até 2 TB) aparece como a pasta /DADOS:
// o Windows a vê com letra de unidade e os apps usam caminhos normais ("/DADOS/amps/X.NBN").
// Trava: nunca segurar FS e DADOS ao mesmo tempo; as duas pedem SD_BUS por último.
static DADOS: SpinLock<Option<ExFat<SdRaw>>> = SpinLock::new(None);
const NOME_DADOS: &str = "dados";

/// Se `path` está dentro de /DADOS (e o volume está montado), devolve o resto ("" = a própria pasta).
fn em_dados(path: &str) -> Option<String> {
    let p = path.trim_start_matches('/');
    let (head, resto) = p.split_once('/').unwrap_or((p, ""));
    if head == NOME_DADOS && DADOS.lock(|d| d.is_some()) {
        Some(resto.to_string())
    } else {
        None
    }
}

fn erro_store(e: StoreError) -> &'static str {
    match e {
        StoreError::Io => "erro de leitura/gravacao no cartao",
        StoreError::Formato => "exFAT invalido",
        StoreError::Crc => "exFAT corrompido",
        StoreError::Limites => "exFAT fora dos limites",
        StoreError::Cheio => "sem espaco no /DADOS",
        StoreError::Argumento => "caminho ou nome invalido",
    }
}

fn com_dados<R>(f: impl FnOnce(&mut ExFat<SdRaw>) -> Result<R, StoreError>) -> Result<R, &'static str> {
    DADOS.lock(|d| f(d.as_mut().ok_or("sem /DADOS")?).map_err(erro_store))
}

fn dir_entry(e: &leanos_store::exfat::Entrada) -> DirEntry {
    DirEntry { name: e.nome.clone(), is_dir: e.dir, cluster: e.primeiro, size: e.tam.min(u32::MAX as u64) as u32 }
}

/// Monta a partição exFAT (a primeira de tipo 0x07) como /DADOS.
/// Chame depois de `init()` (que guarda o identificador da controladora). Retorna uma descrição.
pub fn init_dados() -> String {
    let Some(mut dev) = SdRaw::novo() else { return String::from("sem cartao SD") };
    let mut mbr = [0u8; 512];
    if dev.read(0, &mut mbr).is_err() || mbr[510] != 0x55 || mbr[511] != 0xAA {
        return String::from("sem MBR");
    }
    for i in 0..4 {
        let e = 446 + i * 16;
        if mbr[e + 4] != 0x07 {
            continue;
        }
        let lba = u32::from_le_bytes([mbr[e + 8], mbr[e + 9], mbr[e + 10], mbr[e + 11]]) as u64;
        match ExFat::mount(dev, lba) {
            Ok(mut v) => {
                let (livres, total) = v.uso().unwrap_or((0, 0));
                let kib = v.bytes_por_cluster() / 1024;
                let desc = format!(
                    "/{NOME_DADOS} exFAT {:?}, {} ({} livres), clusters de {} KiB",
                    v.label(),
                    tamanho_curto(total * kib),
                    tamanho_curto(livres * kib),
                    kib
                );
                DADOS.lock(|d| *d = Some(v));
                #[cfg(feature = "demo_etapas")]
                autoteste_etapas();
                return desc;
            }
            Err(e) => return format!("particao 0x07 em {lba} nao monta como exFAT ({e:?})"),
        }
    }
    String::from("sem particao exFAT (/DADOS indisponivel)")
}

/// "12 GiB" ou "800 MiB" (para o comando `info`).
fn tamanho_curto(kib: u64) -> String {
    if kib >= 1 << 20 { format!("{} GiB", kib >> 20) } else { format!("{} MiB", kib >> 10) }
}

/// Resumo dos volumes para o `info`: a FAT de boot e o /DADOS (exFAT) com o espaço livre.
pub fn resumo() -> String {
    let fat = if is_mounted() { "cartao SD (FAT32)" } else { "so os programas embutidos" };
    // `uso()` usa o cache de clusters livres: não lê o cartão.
    let dados = DADOS.lock(|d| {
        d.as_mut().and_then(|v| {
            let kib = v.bytes_por_cluster() / 1024;
            v.uso().ok().map(|(livres, total)| (livres * kib, total * kib))
        })
    });
    match dados {
        Some((livre, total)) => {
            format!("{fat}; /{NOME_DADOS} exFAT: {} livres de {}", tamanho_curto(livre), tamanho_curto(total))
        }
        None => String::from(fat),
    }
}

/// Arquivo novo sendo gravado em etapas, com o processo dono. Na FAT32 de boot os clusters só são reservados
/// na memória; no /dados (exFAT) são reservados no bitmap desde o começo (e devolvidos se a gravação for
/// descartada). Nos dois casos o arquivo só aparece no diretório em `create_finish`.
enum Job {
    Fat(fat32::NewFile),
    Dados(NovoArquivo),
}

static JOB: SpinLock<Option<(u64, Job)>> = SpinLock::new(None);

/// Dados que o app já entregou (`create_write`) e ainda não formam um pedaço inteiro do arquivo em criação.
static WBUF: SpinLock<Vec<u8>> = SpinLock::new(Vec::new());

/// Dono atual da gravação em etapas (0 = ninguém). Usado só para decidir se um job parado
/// pertence a um processo que já morreu.
fn job_owner() -> Option<u64> {
    JOB.lock(|j| j.as_ref().map(|(o, _)| *o))
}

/// Autoteste (feature `demo_etapas`, só no QEMU): gravação em etapas, abortar, leitura por faixa e `df` no /dados.
/// Imprime linhas "ETAPAS ok/FALHOU: ..." no serial.
#[cfg(feature = "demo_etapas")]
fn autoteste_etapas() {
    use crate::println;
    fn pad(off: usize, i: usize) -> u8 {
        ((off + i) as u8).wrapping_mul(13) ^ 0x5A
    }
    fn confere(c: bool, msg: &str) {
        println!("ETAPAS {}: {msg}", if c { "ok" } else { "FALHOU" });
    }
    let owner = 1;
    let df0 = usage_kib_at("/dados/x");
    println!("ETAPAS df: /dados {:?}  /(FAT) {:?}", df0, usage_kib_at("/"));
    confere(df0.is_ok(), "df do /dados");
    for (i, tam) in [300_000usize, 70_000, 5].into_iter().enumerate() {
        let nome = create_begin_in(owner, "/dados/capturas", "scr", "bmp", tam);
        confere(nome.as_deref() == Ok(&alloc::format!("scr{:05}.bmp", i + 1)[..]), &alloc::format!("create_begin_in -> {nome:?}"));
        let mut passos = 0;
        let mut maior = 0;
        loop {
            let r = create_step(owner, &mut |off, buf| {
                maior = maior.max(buf.len());
                for (k, b) in buf.iter_mut().enumerate() {
                    *b = pad(off, k);
                }
            });
            passos += 1;
            match r {
                Ok((feito, total)) if feito >= total => break,
                Ok(_) => {}
                Err(e) => {
                    confere(false, &alloc::format!("create_step: {e}"));
                    break;
                }
            }
        }
        confere(maior <= 64 * 1024, &alloc::format!("{passos} etapas de ate {maior} bytes (tam {tam})"));
        let n = create_finish(owner);
        confere(n == Ok(i as u32 + 1), &alloc::format!("create_finish -> {n:?}"));
        let caminho = alloc::format!("/dados/capturas/scr{:05}.bmp", i + 1);
        match read_file(&caminho) {
            Ok(d) => confere(d.len() == tam && d.iter().enumerate().all(|(k, &b)| b == pad(0, k)), &alloc::format!("conteudo de {caminho} ({} bytes)", d.len())),
            Err(e) => confere(false, &alloc::format!("ler {caminho}: {e}")),
        }
        if tam > 130_000 {
            let mut b = [0u8; 1000];
            let lidos = read_at(&caminho, 123_457, &mut b);
            confere(lidos == Ok(1000) && b.iter().enumerate().all(|(k, &x)| x == pad(123_457, k)), "read_at(123457, 1000)");
        }
    }
    // Abortar devolve os clusters.
    let antes = usage_kib_at("/dados/x").map(|u| u.0).unwrap_or(0);
    let r = create_begin_in(owner, "/dados/capturas", "scr", "bmp", 200_000);
    let reservado = usage_kib_at("/dados/x").map(|u| u.0).unwrap_or(0);
    let _ = create_step(owner, &mut |_, b| b.fill(1));
    create_abort(owner);
    let depois = usage_kib_at("/dados/x").map(|u| u.0).unwrap_or(0);
    confere(r.is_ok() && reservado < antes && depois == antes, &alloc::format!("abortar: livre {antes} -> {reservado} -> {depois} KiB"));
    match list_dir("/dados/capturas") {
        Ok(l) => {
            confere(l.len() == 3, &alloc::format!("{} arquivos em /dados/capturas", l.len()));
            for e in l {
                println!("ETAPAS   {} {} bytes", e.name, e.size);
            }
        }
        Err(e) => confere(false, &alloc::format!("list_dir: {e}")),
    }
    println!("ETAPAS fim");
}

// ------------------------------------------------------------------ sdinfo: identificação e desempenho do cartão

/// Texto `chave=valor` do cartão (SYS_FS op 16): modo 0 = identificação (CID/CSD/OCR/SCR/SD Status/CMD6 consulta, clock,
/// largura), 1 = estatísticas do driver (tempo por tipo de comando, pico de bloqueio, erros), 2 = zera as estatísticas,
/// 3 = microbench (CMD17 em 256 setores espalhados, CMD24 e escrita de 4 KiB aleatória em área reservada e devolvida,
/// FAT de boot: escrita e leitura de 4 MiB). O modo 3 demora alguns segundos.
pub fn sd_texto(modo: u64) -> String {
    use crate::drivers::sdhci;
    match modo {
        0 => match SD_HANDLE.lock(|h| h.clone()) {
            Some(sd) => SD_BUS.lock(|_| sd.texto_identificacao()),
            None => String::from("erro=sem cartao SD\n"),
        },
        1 => sdhci::texto_estatisticas(),
        2 => {
            sdhci::zera_estatisticas();
            String::new()
        }
        3 => sd_microbench(),
        _ => String::from("erro=modo desconhecido\n"),
    }
}

/// MiB/s com duas casas, em texto ("7.58").
fn mibs_txt(bytes: u64, us: u64) -> String {
    if us == 0 {
        return String::from("0.00");
    }
    let x100 = bytes as u128 * 1_000_000 * 100 / us as u128 / (1 << 20);
    format!("{}.{:02}", x100 / 100, x100 % 100)
}

fn resume_us(nome: &str, v: &mut Vec<u64>, t: &mut String) {
    use core::fmt::Write;
    if v.is_empty() {
        return;
    }
    v.sort_unstable();
    let n = v.len() as u64;
    let soma: u64 = v.iter().sum();
    let p99 = v[(((n * 99).div_ceil(100)) as usize).saturating_sub(1).min(v.len() - 1)];
    let _ = writeln!(t, "{nome}_n={n}");
    let _ = writeln!(t, "{nome}_media_us={}", soma / n);
    let _ = writeln!(t, "{nome}_p50_us={}", v[v.len() / 2]);
    let _ = writeln!(t, "{nome}_p99_us={p99}");
    let _ = writeln!(t, "{nome}_max_us={}", v[v.len() - 1]);
}

fn sd_microbench() -> String {
    use crate::arch::timer;
    use crate::drivers::sdhci;
    use core::fmt::Write;
    let mut t = String::new();
    // CMD17: um setor por comando, espalhados pelo cartão inteiro (só leitura: seguro em qualquer endereço).
    if let Some(mut dev) = SdRaw::novo() {
        let cap = dev.sectors();
        let mut v: Vec<u64> = Vec::new();
        let mut buf = [0u8; 512];
        for i in 0..256u64 {
            let lba = (i * (cap / 256) + i * 8) % cap;
            let t0 = timer::uptime_us();
            if dev.read(lba, &mut buf).is_ok() {
                v.push(timer::uptime_us().saturating_sub(t0));
            }
        }
        resume_us("cmd17", &mut v, &mut t);
    }
    // CMD24 (1 setor) e escrita de 4 KiB aleatória: numa área do /dados reservada só para isto e devolvida.
    match com_dados(|v| v.medir_escrita(128, &mut || timer::uptime_us())) {
        Ok((mut u, mut a)) => {
            resume_us("cmd24", &mut u, &mut t);
            resume_us("escrita_4k_aleatoria", &mut a, &mut t);
        }
        Err(e) => {
            let _ = writeln!(t, "escrita_micro_erro={e}");
        }
    }
    // FAT de boot: 4 MiB escritos em etapas pelo caminho do kernel (blocos de 64 KiB) e lidos de volta.
    if is_mounted() {
        let tam = 4usize << 20;
        let owner = 1u64;
        let (b0, w0) = (sdhci::ocupado_us(), timer::uptime_us());
        match create_begin(owner, "bnc", "tmp", tam) {
            Ok(nome) => {
                let mut ok = true;
                loop {
                    match create_step(owner, &mut |off, buf| {
                        for (i, b) in buf.iter_mut().enumerate() {
                            *b = ((off + i) as u8) ^ 0x3C;
                        }
                    }) {
                        Ok((feito, total)) if feito >= total => break,
                        Ok(_) => {}
                        Err(e) => {
                            let _ = writeln!(t, "fat_erro=escrita: {e}");
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    ok = create_finish(owner).is_ok();
                }
                let (b1, w1) = (sdhci::ocupado_us(), timer::uptime_us());
                if ok {
                    let wall = w1 - w0;
                    let _ = writeln!(t, "fat_escrita_mibs={}", mibs_txt(tam as u64, wall));
                    let _ = writeln!(t, "fat_escrita_ms={}", wall / 1000);
                    let _ = writeln!(t, "fat_escrita_cpu_driver_pct={}", (b1 - b0) * 100 / wall.max(1));
                    let caminho = format!("/{nome}");
                    let (b2, w2) = (sdhci::ocupado_us(), timer::uptime_us());
                    match read_file_limited(&caminho, tam + 1) {
                        Ok(d) => {
                            let (b3, w3) = (sdhci::ocupado_us(), timer::uptime_us());
                            let wall = w3 - w2;
                            let bom = d.len() == tam && d.iter().enumerate().all(|(i, &b)| b == (i as u8) ^ 0x3C);
                            let _ = writeln!(t, "fat_leitura_mibs={}", mibs_txt(tam as u64, wall));
                            let _ = writeln!(t, "fat_leitura_ms={}", wall / 1000);
                            let _ = writeln!(t, "fat_leitura_cpu_driver_pct={}", (b3 - b2) * 100 / wall.max(1));
                            let _ = writeln!(t, "fat_conteudo={}", if bom { "conferido" } else { "DIFERENTE" });
                        }
                        Err(e) => {
                            let _ = writeln!(t, "fat_erro=leitura: {e}");
                        }
                    }
                    if remove(&caminho).is_err() {
                        let _ = writeln!(t, "fat_erro=nao apagou {caminho}");
                    }
                } else {
                    create_abort(owner);
                    let _ = writeln!(t, "fat_erro=gravacao incompleta");
                }
            }
            Err(e) => {
                let _ = writeln!(t, "fat_erro=begin: {e}");
            }
        }
    } else {
        let _ = writeln!(t, "fat_erro=FAT de boot nao montada");
    }
    t
}

/// O /dados (exFAT) está montado?
pub fn dados_montado() -> bool {
    DADOS.lock(|d| d.is_some())
}

/// Descarta um job parado (do próprio processo recomeçando, ou de quem já saiu); falha se OUTRO processo vivo
/// está gravando. O job do /dados devolve os clusters reservados. Chame SEM segurar `FS` nem `DADOS`.
fn descarta_job_antigo(owner: u64) -> Result<(), &'static str> {
    WBUF.lock(|b| b.clear());
    if let Some(o) = job_owner() {
        if o != owner && matches!(crate::task::wait_status(o), crate::task::WaitStatus::Running) {
            return Err("outra gravacao em andamento");
        }
        if let Some((_, Job::Dados(f))) = JOB.lock(|j| j.take()) {
            let _ = com_dados(|v| v.abortar(f));
        } else {
            JOB.lock(|j| *j = None);
        }
    }
    Ok(())
}

/// Etapa 1: escolhe o nome (`<prefixo>NNNNN.<ext>`) na raiz da FAT de boot e reserva espaço para `size` bytes.
/// Só uma gravação por vez: se outro processo vivo já está gravando, falha.
pub fn create_begin(owner: u64, prefix: &str, ext: &str, size: usize) -> Result<String, &'static str> {
    descarta_job_antigo(owner)?;
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        let file = fs.begin_file(prefix, ext, size)?;
        let name = Fat32::<Sdhci>::file_name(&file);
        JOB.lock(|j| *j = Some((owner, Job::Fat(file))));
        Ok(name)
    })
}

/// Como `create_begin`, mas na pasta `dir`: "/dados/capturas" (criada se faltar) grava no exFAT, SEM guardar o
/// arquivo na RAM; "" ou "/" é a raiz da FAT de boot. Devolve o nome escolhido.
pub fn create_begin_in(owner: u64, dir: &str, prefix: &str, ext: &str, size: usize) -> Result<String, &'static str> {
    if let Some(r) = em_dados(dir) {
        descarta_job_antigo(owner)?;
        let f = com_dados(|v| v.comecar_numerado(&r, prefix, ext, size as u64))?;
        let nome = f.caminho.rsplit('/').next().unwrap_or("").to_string();
        JOB.lock(|j| *j = Some((owner, Job::Dados(f))));
        return Ok(nome);
    }
    if dir.trim_matches('/').is_empty() {
        return create_begin(owner, prefix, ext, size);
    }
    Err("pasta de gravacao nao suportada")
}

/// Começa o arquivo `path` (em /dados, que NÃO pode existir) com `size` bytes conhecidos de antemão, para um app
/// gravar em blocos de qualquer tamanho com `create_write` (sem limite de tamanho do arquivo nem de RAM).
/// Só uma gravação por vez; no FAT32 de boot não existe (use `write_file`, até 60 KiB).
pub fn create_begin_path(owner: u64, path: &str, size: u64) -> Result<(), &'static str> {
    let Some(r) = em_dados(path) else { return Err("gravacao em etapas por caminho so no /dados") };
    descarta_job_antigo(owner)?;
    let f = com_dados(|v| v.comecar(&r, size))?;
    JOB.lock(|j| *j = Some((owner, Job::Dados(f))));
    Ok(())
}

/// Entrega mais bytes do arquivo aberto com `create_begin_path`: junta até um pedaço (até 64 KiB) e grava. Erro se
/// passar do tamanho declarado (o arquivo é descartado). Devolve quantos bytes aceitou.
pub fn create_write(owner: u64, data: &[u8]) -> Result<u64, &'static str> {
    let no_dados = JOB.lock(|j| matches!(j, Some((o, Job::Dados(_))) if *o == owner));
    if !no_dados {
        return Err("nenhum arquivo em criacao");
    }
    let Some((_, Job::Dados(mut f))) = JOB.lock(|j| j.take()) else { return Err("nenhum arquivo em criacao") };
    let r: Result<(), &'static str> = (|| {
        let pendente = WBUF.lock(|b| b.len() as u64);
        if data.len() as u64 > f.tam - f.escrito - pendente {
            return Err("dados alem do tamanho declarado");
        }
        for parte in data.chunks(64 * 1024) {
            WBUF.lock(|b| b.extend_from_slice(parte));
            loop {
                let n = com_dados(|v| Ok(v.proximo_pedaco(&f)))?;
                if n == 0 || WBUF.lock(|b| b.len()) < n {
                    break;
                }
                let pedaco: Vec<u8> = WBUF.lock(|b| b.drain(..n).collect());
                com_dados(|v| v.escrever_pedaco(&mut f, &mut |_, buf| buf.copy_from_slice(&pedaco[..buf.len()])))?;
            }
        }
        Ok(())
    })();
    match r {
        Ok(()) => {
            JOB.lock(|j| *j = Some((owner, Job::Dados(f))));
            Ok(data.len() as u64)
        }
        Err(e) => {
            WBUF.lock(|b| b.clear());
            let _ = com_dados(|v| v.abortar(f)); // devolve os clusters reservados
            Err(e)
        }
    }
}

/// Etapa 2 (repetir): grava mais um pedaço (até 64 KiB). Retorna (bytes gravados, total).
pub fn create_step(owner: u64, fill: &mut dyn FnMut(usize, &mut [u8])) -> Result<(usize, usize), &'static str> {
    let no_dados = JOB.lock(|j| matches!(j, Some((o, Job::Dados(_))) if *o == owner));
    if no_dados {
        let Some((_, Job::Dados(mut f))) = JOB.lock(|j| j.take()) else { return Err("nenhum arquivo em criacao") };
        return match com_dados(|v| v.escrever_pedaco(&mut f, fill)) {
            Ok(_) => {
                let progress = (f.escrito.min(f.tam) as usize, f.tam as usize);
                JOB.lock(|j| *j = Some((owner, Job::Dados(f))));
                Ok(progress)
            }
            Err(e) => {
                let _ = com_dados(|v| v.abortar(f)); // devolve os clusters reservados
                Err(e)
            }
        };
    }
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        if job_owner() != Some(owner) {
            return Err("nenhum arquivo em criacao");
        }
        let Some((_, Job::Fat(mut file))) = JOB.lock(|j| j.take()) else { return Err("nenhum arquivo em criacao") };
        let result = fs.write_chunk(&mut file, fill);
        let progress = (file.written.min(file.size), file.size);
        // Se deu erro, o arquivo em criação é descartado (nada foi ligado à FAT ainda).
        if result.is_ok() {
            JOB.lock(|j| *j = Some((owner, Job::Fat(file))));
        }
        result.map(|_| progress)
    })
}

/// Etapa 3: liga o arquivo ao diretório. Retorna o número do arquivo.
/// Só conclui se todos os dados foram gravados (senão o arquivo teria lixo do cartão).
pub fn create_finish(owner: u64) -> Result<u32, &'static str> {
    let no_dados = JOB.lock(|j| matches!(j, Some((o, Job::Dados(_))) if *o == owner));
    if no_dados {
        let Some((_, Job::Dados(f))) = JOB.lock(|j| j.take()) else { return Err("nenhum arquivo em criacao") };
        if f.escrito < f.tam {
            let _ = com_dados(|v| v.abortar(f));
            return Err("gravacao incompleta");
        }
        return match com_dados(|v| v.concluir(&f)) {
            Ok(()) => Ok(f.numero),
            Err(e) => {
                let _ = com_dados(|v| v.abortar(f));
                Err(e)
            }
        };
    }
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        if job_owner() != Some(owner) {
            return Err("nenhum arquivo em criacao");
        }
        let Some((_, Job::Fat(file))) = JOB.lock(|j| j.take()) else { return Err("nenhum arquivo em criacao") };
        if file.written < file.size {
            // Descarta: nada foi publicado, os clusters reservados continuam livres.
            return Err("gravacao incompleta");
        }
        fs.finish_file(&file)?;
        Ok(file.number)
    })
}

/// Cancela a gravação em etapas do processo `owner` (se houver), devolvendo os clusters reservados no /dados.
pub fn create_abort(owner: u64) {
    WBUF.lock(|b| b.clear());
    if job_owner() == Some(owner) {
        if let Some((_, Job::Dados(f))) = JOB.lock(|j| j.take()) {
            let _ = com_dados(|v| v.abortar(f));
        } else {
            JOB.lock(|j| *j = None);
        }
    }
}

/// Procura o cartão SD e monta a partição FAT32. Retorna uma descrição.
pub fn init() -> Result<String, String> {
    let mut errors = String::new();
    for &base in board::SDHCI_BASES {
        match Sdhci::new(base) {
            Ok(sd) => {
                let info = format!(
                    "cartao de {} MiB em {:#x} (SDHCI v{})",
                    sd.capacity_bytes >> 20,
                    base,
                    sd.version + 1
                );
                SD_HANDLE.lock(|h| *h = Some(sd.clone()));
                let fs = Fat32::mount(sd).map_err(|e| format!("{info}: {e}"))?;
                let desc = format!("{info}, FAT32 \"{}\"", fs.label);
                FS.lock(|f| *f = Some(fs));
                return Ok(desc);
            }
            Err(e) => errors.push_str(&format!("{base:#x}: {e:?}; ")),
        }
    }
    if errors.is_empty() {
        errors.push_str("nenhuma controladora SD nesta placa");
    }
    Err(errors)
}

pub fn is_mounted() -> bool {
    FS.lock(|f| f.is_some())
}

/// Maior arquivo que o kernel carrega inteiro no heap (o heap tem 32 MiB).
pub const MAX_FILE_BYTES: usize = 16 << 20;
/// Maior executável aceito por `spawn`.
pub const MAX_EXEC_BYTES: usize = 8 << 20;

/// Lê um arquivo do cartão; se não existir lá, tenta os programas embutidos.
/// Falha se o arquivo passar de `MAX_FILE_BYTES`.
pub fn read_file(path: &str) -> Result<Vec<u8>, &'static str> {
    read_file_limited(path, MAX_FILE_BYTES)
}

/// Como `read_file`, mas falha se o arquivo for maior que `max` (antes de ler os dados).
pub fn read_file_limited(path: &str, max: usize) -> Result<Vec<u8>, &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| {
            let e = v.buscar(&r)?.ok_or(StoreError::Argumento)?;
            if e.dir || e.tam as usize > max {
                return Err(StoreError::Argumento);
            }
            v.ler_arquivo(&e)
        });
    }
    let from_sd = FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let entry = fs.lookup(path)?;
        if entry.size as usize > max {
            return Err("arquivo grande demais");
        }
        fs.read_file(&entry)
    });
    match from_sd {
        Ok(data) => Ok(data),
        Err(e) => initramfs::lookup(path).map(|d| d.to_vec()).ok_or(e),
    }
}

/// Tamanho de um arquivo (cartão ou programas embutidos), sem ler os dados.
pub fn file_size(path: &str) -> Result<usize, &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| match v.buscar(&r)? {
            Some(e) if !e.dir => Ok(e.tam as usize),
            _ => Err(StoreError::Argumento),
        });
    }
    let from_sd = FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let entry = fs.lookup(path)?;
        if entry.is_dir { Err("e um diretorio") } else { Ok(entry.size as usize) }
    });
    match from_sd {
        Ok(n) => Ok(n),
        Err(e) => initramfs::lookup(path).map(|d| d.len()).ok_or(e),
    }
}

/// Lê só os primeiros `max` bytes (ou o arquivo todo, se menor): para `readfile` com
/// buffer pequeno de um arquivo enorme.
pub fn read_file_prefix(path: &str, max: usize) -> Result<Vec<u8>, &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| {
            let e = v.buscar(&r)?.ok_or(StoreError::Argumento)?;
            let n = (e.tam as usize).min(max);
            let mut buf = alloc::vec![0u8; n];
            let lidos = v.ler_em(&e, 0, &mut buf)?;
            buf.truncate(lidos);
            Ok(buf)
        });
    }
    let from_sd = FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let entry = fs.lookup(path)?;
        fs.read_file_upto(&entry, max)
    });
    match from_sd {
        Ok(data) => Ok(data),
        Err(e) => initramfs::lookup(path).map(|d| d[..d.len().min(max)].to_vec()).ok_or(e),
    }
}

/// Lê até `buf.len()` bytes de `path` a partir de `desloc` (leitura por faixa, sem carregar o arquivo
/// inteiro). Devolve quantos bytes leu; 0 = fim do arquivo.
/// No `/dados` (exFAT) lê só o necessário. No FAT32 de boot lê o prefixo até `desloc + len` (os arquivos
/// de lá são pequenos: programas e modelos; limite de `MAX_FILE_BYTES`).
pub fn read_at(path: &str, desloc: u64, buf: &mut [u8]) -> Result<usize, &'static str> {
    if buf.is_empty() {
        return Ok(0);
    }
    if let Some(r) = em_dados(path) {
        return com_dados(|v| {
            let e = v.buscar(&r)?.ok_or(StoreError::Argumento)?;
            if e.dir {
                return Err(StoreError::Argumento);
            }
            v.ler_em(&e, desloc, buf)
        });
    }
    let fim = desloc.checked_add(buf.len() as u64).ok_or("faixa invalida")?;
    if fim > MAX_FILE_BYTES as u64 {
        return Err("arquivo grande demais para o cartao de boot (use /dados)");
    }
    let tudo = read_file_prefix(path, fim as usize)?;
    if desloc as usize >= tudo.len() {
        return Ok(0);
    }
    let parte = &tudo[desloc as usize..];
    let n = parte.len().min(buf.len());
    buf[..n].copy_from_slice(&parte[..n]);
    Ok(n)
}

/// Como `stat`, mas com o tamanho em 64 bits (arquivos do /dados podem passar de 4 GiB).
pub fn stat64(path: &str) -> Result<(u64, bool), &'static str> {
    if let Some(r) = em_dados(path) {
        if r.is_empty() {
            return Ok((0, true));
        }
        return com_dados(|v| match v.buscar(&r)? {
            Some(e) => Ok((e.tam, e.dir)),
            None => Err(StoreError::Argumento),
        });
    }
    stat(path).map(|(n, d)| (n as u64, d))
}

pub fn list_dir(path: &str) -> Result<Vec<DirEntry>, &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| Ok(v.listar(&r)?.iter().map(dir_entry).collect()));
    }
    // A raiz ganha a pasta DADOS (volume exFAT), se montado.
    if path.trim_matches('/').is_empty() && DADOS.lock(|d| d.is_some()) {
        let mut l = list_dir_fat(path)?;
        if !l.iter().any(|e| e.name == NOME_DADOS) {
            l.push(DirEntry { name: NOME_DADOS.to_string(), is_dir: true, cluster: 0, size: 0 });
        }
        return Ok(l);
    }
    list_dir_fat(path)
}

/// Listagem para o `ls` e o Tab do shell: igual a `list_dir`, mas em /bin e /lib junta os programas e
/// bibliotecas EMBUTIDOS no kernel (que rodam mesmo que o cartão não os tenha, ou que a pasta do cartão
/// ainda tenha outro nome): o que aparece em /bin é o que dá para executar.
pub fn list_dir_runnable(path: &str) -> Result<Vec<DirEntry>, &'static str> {
    let table = match path.trim_matches('/') {
        "bin" => initramfs::FILES,
        "lib" => initramfs::LIBS,
        _ => return list_dir(path),
    };
    let mut l = list_dir(path).unwrap_or_default();
    for (name, data) in table {
        if !l.iter().any(|e| e.name == *name) {
            l.push(DirEntry { name: (*name).into(), is_dir: false, cluster: 0, size: data.len() as u32 });
        }
    }
    Ok(l)
}

fn list_dir_fat(path: &str) -> Result<Vec<DirEntry>, &'static str> {
    if !is_mounted() {
        // Sem cartão: só existe / com BIN/ dentro, e os programas embutidos.
        let entry = |name: &str, is_dir: bool, size: usize| DirEntry {
            name: name.into(),
            is_dir,
            cluster: 0,
            size: size as u32,
        };
        return match path.trim_matches('/') {
            "" => Ok(alloc::vec![entry("bin", true, 0)]),
            "bin" => {
                Ok(initramfs::FILES.iter().map(|(n, d)| entry(n, false, d.len())).collect())
            }
            _ => Err("diretorio nao encontrado"),
        };
    }
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let cluster = if path.trim_matches('/').is_empty() {
            fs.root()
        } else {
            let e = fs.lookup(path)?;
            if !e.is_dir {
                return Err("nao e um diretorio");
            }
            e.cluster
        };
        fs.read_dir(cluster)
    })
}

// ------------------------------------------------------------------ gerenciador de arquivos
//
// Operações por caminho ("/bin/hello"), usadas pelo app `fc` (syscall `fs`). Só no cartão SD
// e só com nomes 8.3 (veja fat32.rs). Cada uma segura a trava do sistema de arquivos até o fim.

/// Separa "/A/B/C" em ("/A/B", "C").
fn split_path(path: &str) -> Result<(&str, &str), &'static str> {
    let p = path.trim_end_matches('/');
    let (parent, name) = p.rsplit_once('/').unwrap_or(("", p));
    if name.is_empty() { Err("caminho invalido") } else { Ok((parent, name)) }
}

fn with_fs<R>(f: impl FnOnce(&mut Fat32<Sdhci>) -> Result<R, &'static str>) -> Result<R, &'static str> {
    FS.lock(|g| f(g.as_mut().ok_or("sem cartao SD")?))
}

fn dir_cluster(fs: &mut Fat32<Sdhci>, path: &str) -> Result<u32, &'static str> {
    if path.trim_matches('/').is_empty() {
        return Ok(fs.root());
    }
    let e = fs.lookup(path)?;
    if e.is_dir { Ok(e.cluster) } else { Err("nao e um diretorio") }
}

/// Existe? `Some((tamanho, é_diretório))`.
pub fn stat(path: &str) -> Result<(u32, bool), &'static str> {
    if path.trim_matches('/').is_empty() {
        return Ok((0, true));
    }
    if let Some(r) = em_dados(path) {
        if r.is_empty() {
            return Ok((0, true));
        }
        return com_dados(|v| match v.buscar(&r)? {
            Some(e) => Ok((e.tam.min(u32::MAX as u64) as u32, e.dir)),
            None => Err(StoreError::Argumento),
        });
    }
    with_fs(|fs| fs.lookup(path).map(|e| (e.size, e.is_dir)))
}

pub fn mkdir(path: &str) -> Result<(), &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| v.criar_pasta(&r));
    }
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        fs.mkdir(dir, name)
    })
}

/// Apaga um arquivo ou um diretório vazio.
pub fn remove(path: &str) -> Result<(), &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| v.apagar(&r));
    }
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        let found = fs.find_entry(dir, name)?.ok_or("arquivo nao encontrado")?;
        fs.remove(dir, &found)
    })
}

/// Move ou renomeia (no mesmo volume, sem copiar dados).
pub fn rename(src: &str, dst: &str) -> Result<(), &'static str> {
    match (em_dados(src), em_dados(dst)) {
        (Some(a), Some(b)) => return com_dados(|v| v.renomear(&a, &b)),
        (None, None) => {}
        _ => return Err("mover entre o cartao de boot e /DADOS: copie e apague"),
    }
    let (sp, sn) = split_path(src)?;
    let (dp, dn) = split_path(dst)?;
    let norm = |s: &str| s.trim_matches('/').to_string();
    let (s_full, d_full) = (norm(src), norm(dst));
    if s_full == d_full {
        return Err("origem e destino sao iguais");
    }
    if d_full.starts_with(&format!("{s_full}/")) {
        return Err("nao da para mover uma pasta para dentro dela mesma");
    }
    with_fs(|fs| {
        let sd = dir_cluster(fs, sp)?;
        let found = fs.find_entry(sd, sn)?.ok_or("arquivo nao encontrado")?;
        let dd = dir_cluster(fs, dp)?;
        fs.rename(sd, &found, dd, dn)
    })
}

/// Copia um arquivo (não diretório) para um nome novo.
pub fn copy_file(src: &str, dst: &str) -> Result<(), &'static str> {
    if em_dados(src).is_some() || em_dados(dst).is_some() {
        // Entre volumes (ou dentro do /DADOS): lê inteiro e grava.
        let data = read_file_limited(src, MAX_FILE_BYTES)?;
        return write_file(dst, &data);
    }
    let (dp, dn) = split_path(dst)?;
    with_fs(|fs| {
        let entry = fs.lookup(src)?;
        if entry.is_dir {
            return Err("e um diretorio");
        }
        let data = fs.read_file(&entry)?;
        let dd = dir_cluster(fs, dp)?;
        fs.create_file(dd, dn, &data)
    })
}

/// (KiB livres, KiB totais) do cartão.
pub fn usage_kib() -> Result<(u64, u64), &'static str> {
    with_fs(|fs| {
        let (free, total) = fs.usage()?;
        // Em bytes antes de dividir: com cluster de 512 B (imagem de teste do QEMU) `bytes / 1024` dava 0.
        let bpc = fs.bytes_per_cluster() as u64;
        Ok((free as u64 * bpc / 1024, total as u64 * bpc / 1024))
    })
}

/// (KiB livres, KiB totais) do volume de `path`: "/dados/..." é o exFAT; o resto é a FAT32 de boot.
pub fn usage_kib_at(path: &str) -> Result<(u64, u64), &'static str> {
    if em_dados(path).is_some() {
        // `uso()` usa o cache de clusters livres: não lê o cartão.
        return com_dados(|v| {
            let (livres, total) = v.uso()?;
            let kib = v.bytes_por_cluster() / 1024;
            Ok((livres * kib, total * kib))
        });
    }
    usage_kib()
}

/// Grava `data` em `path` (cria; se já existir, troca o conteúdo).
pub fn write_file(path: &str, data: &[u8]) -> Result<(), &'static str> {
    if let Some(r) = em_dados(path) {
        return com_dados(|v| v.criar_arquivo(&r, data));
    }
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        if let Some(found) = fs.find_entry(dir, name)? {
            fs.remove(dir, &found)?;
        }
        fs.create_file(dir, name, data)
    })
}
