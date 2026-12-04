//! A/B do kernel pelo `tryboot` do firmware do Pi (docs/UPDATE.md, fase 3, etapa 2b). Maquina de estados PURA (sem E/S propria:
//! tudo passa pelo trait [`Fs`]), para testar no PC a volta automatica e a queda de energia em cada passo.
//!
//! Desenho (nenhum arquivo que o firmware le e sobrescrito no lugar):
//! - dois slots de kernel na FAT: A = `/leanos.img` (o de sempre) e B = `/leanos-b.img`;
//! - `config.txt` e fixo e termina com `include slot.txt`; `kernel=leanos.img` fica ANTES do include (padrao = A);
//! - `/slot.txt` AUSENTE = slot A ativo; `/slot.txt` com `kernel=leanos-b.img` (+ `cmdline=slot-b.txt`) = slot B ativo.
//!   Trocar de slot e criar ou apagar UM arquivo pequeno (uma operacao de diretorio);
//! - a atualizacao grava o kernel novo SO no slot inativo, confere o SHA-256 relendo, cria `/pendente.txt` e `/tryboot.txt`
//!   (copia do config.txt + `kernel=<slot novo>`), e reinicia com o flag `tryboot` (vale um boot so);
//! - o boot em tryboot que subir no slot novo CONFIRMA: troca `slot.txt`, apaga `tryboot.txt`, e a instalacao dos demais
//!   arquivos continua (`fase instalando`, retomavel); se nao confirmar (travou, desligou, kernel ruim) o proximo boot normal
//!   usa o slot antigo, intacto, e o app registra que VOLTOU.
//!
//! Ordem das operacoes e o que a queda de energia deixa: ver os testes `queda_de_energia_*` (cada passo e cortado).
use core::fmt::Write;

use crate::BufW;

/// Acesso ao cartao (FAT) pelo app; nos testes, uma FAT simulada que pode "perder a energia".
pub trait Fs {
    fn existe(&self, p: &str) -> bool;
    fn ler(&self, p: &str, buf: &mut [u8]) -> Option<usize>;
    /// Cria ou troca o arquivo (conteudo pequeno). Tudo-ou-nada.
    fn gravar(&mut self, p: &str, d: &[u8]) -> bool;
    fn remover(&mut self, p: &str) -> bool;
    /// Move para um nome que NAO existe (a FAT recusa se existir).
    fn renomear(&mut self, de: &str, para: &str) -> bool;
    /// Copia `origem` para `destino` (substitui) e CONFERE tamanho e SHA-256 relendo o destino; false se nao bateu.
    fn copiar_conferido(&mut self, origem: &str, destino: &str, tam: u64, sha: &[u8; 32]) -> bool;
    /// SHA-256 do arquivo se existir com exatamente `tam` bytes.
    fn hash_de(&self, p: &str, tam: u64) -> Option<[u8; 32]>;
}

pub const SLOT_TXT: &str = "/slot.txt";
pub const TRYBOOT_TXT: &str = "/tryboot.txt";
pub const PENDENTE_TXT: &str = "/pendente.txt";
pub const CONFIG_TXT: &str = "/config.txt";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    A,
    B,
}

impl Slot {
    pub fn kernel(self) -> &'static str {
        match self {
            Slot::A => "/leanos.img",
            Slot::B => "/leanos-b.img",
        }
    }
    fn kernel_cfg(self) -> &'static str {
        match self {
            Slot::A => "leanos.img",
            Slot::B => "leanos-b.img",
        }
    }
    pub fn marca_arquivo(self) -> &'static str {
        match self {
            Slot::A => "/slot-a.txt",
            Slot::B => "/slot-b.txt",
        }
    }
    fn marca_cfg(self) -> &'static str {
        match self {
            Slot::A => "slot-a.txt",
            Slot::B => "slot-b.txt",
        }
    }
    pub fn outro(self) -> Slot {
        match self {
            Slot::A => Slot::B,
            Slot::B => Slot::A,
        }
    }
    pub fn letra(self) -> &'static str {
        match self {
            Slot::A => "a",
            Slot::B => "b",
        }
    }
    /// Qual slot o firmware carregou, pela linha de comando do kernel (`leanos_slot=b`); sem a marca = A.
    pub fn de_bootargs(bootargs: &str) -> Slot {
        if bootargs.split_whitespace().any(|t| t == "leanos_slot=b") { Slot::B } else { Slot::A }
    }
}

/// Slot ativo no boot normal, segundo `/slot.txt`.
pub fn slot_ativo(fs: &impl Fs) -> Slot {
    let mut b = [0u8; 256];
    match fs.ler(SLOT_TXT, &mut b) {
        Some(n) => {
            let t = core::str::from_utf8(&b[..n]).unwrap_or("");
            if t.lines().any(|l| l.trim() == "kernel=leanos-b.img") { Slot::B } else { Slot::A }
        }
        None => Slot::A,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    Tentando,
    Instalando,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pendente {
    pub pacote: u32,
    pub alvo: Slot,
    pub fase: Fase,
}

pub fn parse_pendente(t: &str) -> Option<Pendente> {
    let (mut pacote, mut alvo, mut fase) = (None, None, None);
    for l in t.lines() {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("pacote ") {
            pacote = v.trim().parse::<u32>().ok();
        } else if let Some(v) = l.strip_prefix("alvo ") {
            alvo = match v.trim() {
                "a" => Some(Slot::A),
                "b" => Some(Slot::B),
                _ => None,
            };
        } else if let Some(v) = l.strip_prefix("fase ") {
            fase = match v.trim() {
                "tentando" => Some(Fase::Tentando),
                "instalando" => Some(Fase::Instalando),
                _ => None,
            };
        }
    }
    Some(Pendente { pacote: pacote?, alvo: alvo?, fase: fase? })
}

pub fn ler_pendente(fs: &impl Fs) -> Option<Pendente> {
    let mut b = [0u8; 128];
    let n = fs.ler(PENDENTE_TXT, &mut b)?;
    parse_pendente(core::str::from_utf8(&b[..n]).ok()?)
}

fn gravar_pendente(fs: &mut impl Fs, p: &Pendente) -> bool {
    let mut b = [0u8; 128];
    let mut w = BufW::new(&mut b);
    let fase = if p.fase == Fase::Tentando { "tentando" } else { "instalando" };
    let _ = write!(w, "pacote {}\nalvo {}\nfase {}\n", p.pacote, p.alvo.letra(), fase);
    let n = w.n;
    fs.gravar(PENDENTE_TXT, &b[..n])
}

/// `config.txt` serve para o A/B? (kernel padrao antes e `include slot.txt` no fim; senao trocar de slot nao tem efeito.)
pub fn config_com_include(config: &str) -> bool {
    config.lines().any(|l| l.trim() == "include slot.txt")
}

/// Texto do `tryboot.txt`: o `config.txt` atual + o slot de teste (as linhas ao FIM vencem as anteriores).
pub fn compor_tryboot<'a>(config: &str, alvo: Slot, out: &'a mut [u8]) -> Option<&'a str> {
    let mut w = BufW::new(out);
    let sep = if config.ends_with('\n') { "" } else { "\n" };
    let _ = write!(w, "{config}{sep}# tryboot do update (fase 3): so vale um boot\nkernel={}\ncmdline={}\n", alvo.kernel_cfg(), alvo.marca_cfg());
    let n = w.n;
    if n < config.len() { None } else { core::str::from_utf8(&out[..n]).ok() }
}

/// Texto do `slot.txt` quando o slot B esta ativo.
fn slot_b_txt() -> &'static str {
    "kernel=leanos-b.img\ncmdline=slot-b.txt\n"
}

#[derive(Debug, PartialEq, Eq)]
pub enum Erro {
    ConfigSemInclude,
    SemConfig,
    CopiaFalhou,
    GravarFalhou(&'static str),
}

/// PASSO 1 (antes de reiniciar): grava o kernel novo no slot INATIVO, confere, cria `pendente.txt` e depois `tryboot.txt`.
/// Devolve o slot alvo. O chamador reinicia com o flag `tryboot`. Se qualquer passo falhar, desfaz o que criou e o cartao
/// continua como estava.
pub fn preparar(fs: &mut impl Fs, kernel_origem: &str, tam: u64, sha: &[u8; 32], pacote: u32) -> Result<Slot, Erro> {
    let mut cfg = [0u8; 4096];
    let n = fs.ler(CONFIG_TXT, &mut cfg).ok_or(Erro::SemConfig)?;
    let cfg_txt = core::str::from_utf8(&cfg[..n]).map_err(|_| Erro::SemConfig)?;
    if !config_com_include(cfg_txt) {
        return Err(Erro::ConfigSemInclude);
    }
    let ativo = slot_ativo(fs);
    let alvo = ativo.outro();
    // limpa restos de uma tentativa anterior
    fs.remover(TRYBOOT_TXT);
    fs.remover(PENDENTE_TXT);
    // marcas dos dois slots (arquivos minusculos que o firmware passa como linha de comando)
    let mut m = [0u8; 40];
    for s in [Slot::A, Slot::B] {
        let mut w = BufW::new(&mut m);
        let _ = write!(w, "leanos_slot={}\n", s.letra());
        let k = w.n;
        if !fs.gravar(s.marca_arquivo(), &m[..k]) {
            return Err(Erro::GravarFalhou("slot-x.txt"));
        }
    }
    if !fs.copiar_conferido(kernel_origem, alvo.kernel(), tam, sha) {
        return Err(Erro::CopiaFalhou);
    }
    let p = Pendente { pacote, alvo, fase: Fase::Tentando };
    if !gravar_pendente(fs, &p) {
        return Err(Erro::GravarFalhou("pendente.txt"));
    }
    let mut tb = [0u8; 4400];
    let t = compor_tryboot(cfg_txt, alvo, &mut tb).ok_or(Erro::SemConfig)?;
    if !fs.gravar(TRYBOOT_TXT, t.as_bytes()) {
        fs.remover(PENDENTE_TXT);
        return Err(Erro::GravarFalhou("tryboot.txt"));
    }
    Ok(alvo)
}

/// O que o app faz ao subir (todo boot, antes de qualquer coisa).
#[derive(Debug, PartialEq, Eq)]
pub enum Acao {
    /// nada pendente
    Nada,
    /// subiu no slot novo em tryboot: chame [`confirmar`]
    Confirmar(Pendente),
    /// o slot novo ja esta ativo e falta so terminar a instalacao dos arquivos (retomada): chame o instalador e [`concluir`]
    Instalar(Pendente),
    /// o kernel novo nao confirmou: o cartao voltou (ou nunca saiu) do slot antigo; ja limpei os restos
    Voltou(Pendente),
}

pub fn ao_subir(fs: &mut impl Fs, em_tryboot: bool, bootargs: &str) -> Acao {
    let Some(p) = ler_pendente(fs) else {
        // pendente ilegivel/ausente: um tryboot.txt sem pendente e resto de falha; apaga (o firmware so o le com o flag)
        if fs.existe(TRYBOOT_TXT) && !em_tryboot {
            fs.remover(TRYBOOT_TXT);
        }
        return Acao::Nada;
    };
    let ativo = slot_ativo(fs);
    match p.fase {
        Fase::Instalando => {
            if ativo == p.alvo { Acao::Instalar(p) } else { limpar_volta(fs, p) }
        }
        Fase::Tentando => {
            if ativo == p.alvo {
                // a troca de slot ja foi feita e a queda veio antes de gravar `fase instalando`
                Acao::Confirmar(p)
            } else if em_tryboot && Slot::de_bootargs(bootargs) == p.alvo {
                Acao::Confirmar(p)
            } else {
                limpar_volta(fs, p)
            }
        }
    }
}

fn limpar_volta(fs: &mut impl Fs, p: Pendente) -> Acao {
    fs.remover(TRYBOOT_TXT);
    fs.remover(PENDENTE_TXT);
    // o slot novo (inativo) nao serve mais; apagar so se nao for o ativo
    if p.alvo != slot_ativo(fs) {
        fs.remover(p.alvo.kernel());
    }
    Acao::Voltou(p)
}

/// PASSO 2 (kernel novo em tryboot): torna o slot novo o ativo (UMA operacao de diretorio), marca `fase instalando` e apaga o
/// `tryboot.txt`. Idempotente.
pub fn confirmar(fs: &mut impl Fs, p: Pendente) -> Result<(), Erro> {
    let ok = match p.alvo {
        Slot::B => fs.existe(SLOT_TXT) && slot_ativo(fs) == Slot::B || fs.gravar(SLOT_TXT, slot_b_txt().as_bytes()),
        Slot::A => !fs.existe(SLOT_TXT) || fs.remover(SLOT_TXT),
    };
    if !ok {
        return Err(Erro::GravarFalhou("slot.txt"));
    }
    if !gravar_pendente(fs, &Pendente { fase: Fase::Instalando, ..p }) {
        return Err(Erro::GravarFalhou("pendente.txt"));
    }
    fs.remover(TRYBOOT_TXT);
    Ok(())
}

/// PASSO 3 (depois de instalar os arquivos): encerra a atualizacao.
pub fn concluir(fs: &mut impl Fs) {
    fs.remover(PENDENTE_TXT);
}

/// Instala um arquivo do staging por arquivo temporario: confere o destino (se ja bate, nao faz nada), grava `<destino>.novo`
/// conferindo o SHA-256, apaga o antigo e renomeia. Devolve `true` se trocou. Janela: entre apagar e renomear o arquivo some
/// (so um app/lib; o kernel e o boot nao dependem disso e a retomada refaz a partir do `.novo`).
pub fn instalar_arquivo(fs: &mut impl Fs, origem: &str, destino: &str, tam: u64, sha: &[u8; 32]) -> Result<bool, Erro> {
    if fs.hash_de(destino, tam) == Some(*sha) {
        return Ok(false);
    }
    let mut t = [0u8; 160];
    let mut w = BufW::new(&mut t);
    let _ = write!(w, "{destino}.novo");
    let n = w.n;
    let tmp = core::str::from_utf8(&t[..n]).map_err(|_| Erro::CopiaFalhou)?;
    // retomada: o `.novo` completo de uma rodada anterior ja serve
    if fs.hash_de(tmp, tam) != Some(*sha) && !fs.copiar_conferido(origem, tmp, tam, sha) {
        return Err(Erro::CopiaFalhou);
    }
    fs.remover(destino);
    if !fs.renomear(tmp, destino) {
        return Err(Erro::GravarFalhou("renomear"));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::sha256;
    use std::collections::BTreeMap;
    use std::string::{String, ToString};
    use std::vec::Vec;

    #[derive(Clone)]
    struct Mem {
        arq: BTreeMap<String, (Vec<u8>, bool)>, // conteudo, completo?
        /// operacoes de escrita que ainda "tem energia"; ao chegar a 0 tudo falha (e `caiu` fica true)
        orcamento: Option<usize>,
        caiu: bool,
    }

    impl Mem {
        fn novo() -> Self {
            Mem { arq: BTreeMap::new(), orcamento: None, caiu: false }
        }
        fn com(mut self, p: &str, d: &[u8]) -> Self {
            self.arq.insert(p.to_string(), (d.to_vec(), true));
            self
        }
        fn tick(&mut self) -> bool {
            match &mut self.orcamento {
                None => true,
                Some(0) => {
                    self.caiu = true;
                    false
                }
                Some(n) => {
                    *n -= 1;
                    true
                }
            }
        }
        fn txt(&self, p: &str) -> Option<String> {
            self.arq.get(p).map(|(d, _)| String::from_utf8_lossy(d).to_string())
        }
    }

    impl Fs for Mem {
        fn existe(&self, p: &str) -> bool {
            self.arq.contains_key(p)
        }
        fn ler(&self, p: &str, buf: &mut [u8]) -> Option<usize> {
            let (d, _) = self.arq.get(p)?;
            let n = d.len().min(buf.len());
            buf[..n].copy_from_slice(&d[..n]);
            Some(n)
        }
        fn gravar(&mut self, p: &str, d: &[u8]) -> bool {
            if !self.tick() {
                return false;
            }
            self.arq.insert(p.to_string(), (d.to_vec(), true));
            true
        }
        fn remover(&mut self, p: &str) -> bool {
            if !self.tick() {
                return false;
            }
            self.arq.remove(p).is_some()
        }
        fn renomear(&mut self, de: &str, para: &str) -> bool {
            if self.arq.contains_key(para) || !self.arq.contains_key(de) {
                return false;
            }
            if !self.tick() {
                return false;
            }
            let v = self.arq.remove(de).unwrap();
            self.arq.insert(para.to_string(), v);
            true
        }
        fn copiar_conferido(&mut self, origem: &str, destino: &str, tam: u64, sha: &[u8; 32]) -> bool {
            let Some((d, true)) = self.arq.get(origem).cloned() else { return false };
            if d.len() as u64 != tam || &sha256(&d) != sha {
                return false;
            }
            // 1a escrita deixa o destino PARCIAL; a 2a completa
            if !self.tick() {
                return false;
            }
            self.arq.insert(destino.to_string(), (d[..d.len() / 2].to_vec(), false));
            if !self.tick() {
                return false;
            }
            self.arq.insert(destino.to_string(), (d, true));
            true
        }
        fn hash_de(&self, p: &str, tam: u64) -> Option<[u8; 32]> {
            match self.arq.get(p) {
                Some((d, true)) if d.len() as u64 == tam => Some(sha256(d)),
                _ => None,
            }
        }
    }

    const CFG: &str = "[all]\narm_64bit=1\nkernel=leanos.img\ncmdline=slot-a.txt\ninclude slot.txt\n";
    const K_ANTIGO: &[u8] = b"KERNEL-ANTIGO-0176";
    const K_NOVO: &[u8] = b"KERNEL-NOVO-0178-um-pouco-maior";

    fn cartao() -> Mem {
        Mem::novo().com("/config.txt", CFG.as_bytes()).com("/leanos.img", K_ANTIGO).com("/stage/k", K_NOVO)
    }

    /// O que o FIRMWARE faz: le config.txt (ou tryboot.txt com o flag), aplica o include e acha o kernel. `Some(slot)` se o kernel
    /// existe COMPLETO; `None` = nao sobe.
    fn firmware(fs: &Mem, flag: bool) -> Option<(Slot, Vec<u8>)> {
        let base = if flag && fs.existe(TRYBOOT_TXT) { TRYBOOT_TXT } else { CONFIG_TXT };
        let t = fs.txt(base)?;
        let mut kernel = "leanos.img".to_string();
        for l in t.lines() {
            let l = l.trim();
            if let Some(k) = l.strip_prefix("kernel=") {
                kernel = k.to_string();
            }
            if l == "include slot.txt" {
                if let Some(s) = fs.txt("/slot.txt") {
                    for l2 in s.lines() {
                        if let Some(k) = l2.trim().strip_prefix("kernel=") {
                            kernel = k.to_string();
                        }
                    }
                }
            }
        }
        let slot = if kernel == "leanos-b.img" { Slot::B } else { Slot::A };
        match fs.arq.get(&std::format!("/{kernel}")) {
            Some((d, true)) => Some((slot, d.clone())),
            _ => None,
        }
    }

    fn sha(d: &[u8]) -> [u8; 32] {
        sha256(d)
    }

    #[test]
    fn config_sem_include_recusa() {
        let mut fs = Mem::novo().com("/config.txt", b"[all]\nkernel=leanos.img\n").com("/stage/k", K_NOVO);
        assert_eq!(preparar(&mut fs, "/stage/k", K_NOVO.len() as u64, &sha(K_NOVO), 178), Err(Erro::ConfigSemInclude));
        assert!(!fs.existe(PENDENTE_TXT) && !fs.existe(TRYBOOT_TXT) && !fs.existe("/leanos-b.img"));
    }

    #[test]
    fn caminho_feliz_a_para_b() {
        let mut fs = cartao();
        let alvo = preparar(&mut fs, "/stage/k", K_NOVO.len() as u64, &sha(K_NOVO), 178).unwrap();
        assert_eq!(alvo, Slot::B);
        // antes de reiniciar: boot normal ainda no A antigo; tryboot no B novo
        assert_eq!(firmware(&fs, false), Some((Slot::A, K_ANTIGO.to_vec())));
        assert_eq!(firmware(&fs, true), Some((Slot::B, K_NOVO.to_vec())));
        // boot em tryboot no slot novo: confirma
        let a = ao_subir(&mut fs, true, "leanos_slot=b");
        let Acao::Confirmar(p) = a else { panic!("{a:?}") };
        confirmar(&mut fs, p).unwrap();
        assert!(!fs.existe(TRYBOOT_TXT));
        assert_eq!(firmware(&fs, false), Some((Slot::B, K_NOVO.to_vec())));
        // retomada seguinte: so falta instalar
        assert!(matches!(ao_subir(&mut fs, false, "leanos_slot=b"), Acao::Instalar(_)));
        concluir(&mut fs);
        assert_eq!(ao_subir(&mut fs, false, "leanos_slot=b"), Acao::Nada);
        // o proximo update vai de B para A
        fs.arq.insert("/stage/k2".into(), (b"KERNEL-3".to_vec(), true));
        assert_eq!(preparar(&mut fs, "/stage/k2", 8, &sha(b"KERNEL-3"), 179).unwrap(), Slot::A);
        assert_eq!(firmware(&fs, false), Some((Slot::B, K_NOVO.to_vec())), "boot normal segue no B enquanto nao confirmar");
    }

    #[test]
    fn kernel_ruim_volta_ao_antigo() {
        // o kernel novo nao sobe (trava ou reinicia antes de confirmar): o flag foi gasto, o proximo boot e NORMAL
        let mut fs = cartao();
        preparar(&mut fs, "/stage/k", K_NOVO.len() as u64, &sha(K_NOVO), 178).unwrap();
        // boot normal seguinte: kernel antigo no A
        assert_eq!(firmware(&fs, false), Some((Slot::A, K_ANTIGO.to_vec())));
        let a = ao_subir(&mut fs, false, "");
        assert!(matches!(a, Acao::Voltou(Pendente { pacote: 178, alvo: Slot::B, .. })), "{a:?}");
        assert!(!fs.existe(PENDENTE_TXT) && !fs.existe(TRYBOOT_TXT) && !fs.existe("/leanos-b.img"));
        assert_eq!(firmware(&fs, false), Some((Slot::A, K_ANTIGO.to_vec())));
        assert_eq!(ao_subir(&mut fs, false, ""), Acao::Nada);
    }

    #[test]
    fn tryboot_que_subiu_no_slot_errado_nao_confirma() {
        // o firmware ignorou o tryboot.txt e subiu o kernel de sempre mesmo com o flag
        let mut fs = cartao();
        preparar(&mut fs, "/stage/k", K_NOVO.len() as u64, &sha(K_NOVO), 178).unwrap();
        assert!(matches!(ao_subir(&mut fs, true, ""), Acao::Voltou(_)));
        assert_eq!(firmware(&fs, false), Some((Slot::A, K_ANTIGO.to_vec())));
    }

    #[test]
    fn copia_corrompida_nao_chega_ao_pendente() {
        let mut fs = cartao();
        let mut ruim = sha(K_NOVO);
        ruim[0] ^= 1;
        assert_eq!(preparar(&mut fs, "/stage/k", K_NOVO.len() as u64, &ruim, 178), Err(Erro::CopiaFalhou));
        assert!(!fs.existe(PENDENTE_TXT) && !fs.existe(TRYBOOT_TXT));
        assert_eq!(firmware(&fs, false), Some((Slot::A, K_ANTIGO.to_vec())));
    }

    #[test]
    fn instalar_arquivo_troca_e_pula_o_igual() {
        let mut fs = Mem::novo().com("/stage/b", b"app-novo").com("/bin/x", b"app-velho");
        assert_eq!(instalar_arquivo(&mut fs, "/stage/b", "/bin/x", 8, &sha(b"app-novo")), Ok(true));
        assert_eq!(fs.txt("/bin/x").as_deref(), Some("app-novo"));
        assert!(!fs.existe("/bin/x.novo"));
        assert_eq!(instalar_arquivo(&mut fs, "/stage/b", "/bin/x", 8, &sha(b"app-novo")), Ok(false));
    }

    #[test]
    fn compor_tryboot_poe_o_slot_no_fim() {
        let mut b = [0u8; 4400];
        let t = compor_tryboot(CFG, Slot::B, &mut b).unwrap();
        assert!(t.starts_with(CFG));
        assert!(t.trim_end().ends_with("kernel=leanos-b.img\ncmdline=slot-b.txt"));
    }

    /// Roda o cenario inteiro (preparar -> boot em tryboot -> confirmar -> instalar -> concluir) com a energia caindo no passo
    /// `corte`; depois simula os boots seguintes (sempre NORMAIS: o flag e volatil) ate a atualizacao se resolver, conferindo a
    /// cada boot que o cartao SOBE (kernel completo) e, no fim, que ou voltou ao antigo ou ficou no novo.
    fn cenario(corte: usize, kernel_ruim: bool) -> bool {
        let mut fs = cartao();
        fs.arq.insert("/bin/app".into(), (b"app-velho".to_vec(), true));
        fs.arq.insert("/stage/app".into(), (b"app-novo".to_vec(), true));
        fs.orcamento = Some(corte);
        let tam = K_NOVO.len() as u64;
        let mut em_tryboot = false;
        if preparar(&mut fs, "/stage/k", tam, &sha(K_NOVO), 178).is_ok() && !fs.caiu {
            em_tryboot = !kernel_ruim; // o flag so e usado se o reinicio acontecer; kernel ruim = nao confirma
        }
        if fs.caiu || kernel_ruim {
            em_tryboot = false;
        }
        // reinicio (com ou sem energia perdida)
        let primeiro_boot_tryboot = em_tryboot;
        if primeiro_boot_tryboot {
            // firmware leu tryboot.txt: o slot novo tem de subir
            let (slot, _) = firmware(&fs, true).expect("tryboot sem kernel");
            assert_eq!(slot, Slot::B);
            if let Acao::Confirmar(p) = ao_subir(&mut fs, true, "leanos_slot=b") {
                if confirmar(&mut fs, p).is_ok() && !fs.caiu {
                    let _ = instalar_arquivo(&mut fs, "/stage/app", "/bin/app", 8, &sha(b"app-novo"));
                    if !fs.caiu {
                        concluir(&mut fs);
                    }
                }
            }
        }
        // depois de qualquer queda: boots normais ate resolver
        fs.orcamento = None;
        for _ in 0..4 {
            assert!(firmware(&fs, false).is_some(), "cartao SEM BOOT no corte {corte} (ruim={kernel_ruim})");
            let ba = if slot_ativo(&fs) == Slot::B { "leanos_slot=b" } else { "" };
            match ao_subir(&mut fs, false, ba) {
                Acao::Instalar(_) => {
                    let _ = instalar_arquivo(&mut fs, "/stage/app", "/bin/app", 8, &sha(b"app-novo"));
                    concluir(&mut fs);
                }
                Acao::Confirmar(p) => {
                    // so acontece se a troca de slot ja foi feita (ativo == alvo)
                    confirmar(&mut fs, p).unwrap();
                }
                Acao::Voltou(_) | Acao::Nada => {}
            }
        }
        let (slot, kernel) = firmware(&fs, false).expect("sem boot no fim");
        // estado final coerente: ou tudo antigo, ou kernel novo com o app novo
        match slot {
            Slot::A => {
                assert_eq!(kernel, K_ANTIGO);
                assert!(!fs.existe(PENDENTE_TXT) && !fs.existe(TRYBOOT_TXT), "restos apos volta (corte {corte})");
            }
            Slot::B => {
                assert_eq!(kernel, K_NOVO);
                assert_eq!(fs.txt("/bin/app").as_deref(), Some("app-novo"), "app nao instalado (corte {corte})");
                assert!(!fs.existe(PENDENTE_TXT) && !fs.existe(TRYBOOT_TXT));
            }
        }
        // o app antigo nunca pode ficar sem arquivo nem `.novo` no fim
        assert!(fs.existe("/bin/app") && !fs.existe("/bin/app.novo"), "app sumiu ou sobrou .novo (corte {corte})");
        slot == Slot::B
    }

    #[test]
    fn queda_de_energia_em_cada_passo_nunca_deixa_sem_boot() {
        let mut chegou_ao_novo = false;
        let mut voltou_ao_antigo = false;
        for corte in 0..40 {
            if cenario(corte, false) { chegou_ao_novo = true } else { voltou_ao_antigo = true }
        }
        assert!(chegou_ao_novo && voltou_ao_antigo, "os dois desfechos tem de aparecer na varredura");
    }

    #[test]
    fn kernel_ruim_em_cada_passo_sempre_volta_ao_antigo() {
        for corte in 0..40 {
            assert!(!cenario(corte, true), "kernel ruim nao pode ficar ativo (corte {corte})");
        }
    }
}
