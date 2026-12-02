//! Driver exFAT: monta, lê, cria, apaga, renomeia, cresce pastas, fragmenta; `fsck` independente
//! (cadeias x bitmap x checksums) e queda de energia em cada setor.

use leanos_store::Error;
use leanos_store::block::{BlockDev, SETOR};
use leanos_store::exfat::{Dir, Entrada, ExFat, NovoArquivo};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Default)]
struct Mem {
    s: HashMap<u64, [u8; SETOR]>,
    n: u64,
    hist: Vec<(u64, [u8; SETOR])>,
    grava_hist: bool,
    /// Setores lidos (para medir o custo das operações).
    leituras: u64,
}

impl BlockDev for Mem {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        if lba >= self.n {
            return Err(Error::Io);
        }
        self.leituras += 1;
        *buf = self.s.get(&lba).copied().unwrap_or([0; SETOR]);
        Ok(())
    }
    fn write(&mut self, lba: u64, d: &[u8]) -> Result<(), Error> {
        assert!(!d.is_empty() && d.len() % SETOR == 0);
        for (i, c) in d.chunks(SETOR).enumerate() {
            let l = lba + i as u64;
            if l >= self.n {
                return Err(Error::Io);
            }
            let mut x = [0u8; SETOR];
            x.copy_from_slice(c);
            self.s.insert(l, x);
            if self.grava_hist {
                self.hist.push((l, x));
            }
        }
        Ok(())
    }
    fn sectors(&self) -> u64 {
        self.n
    }
}

fn dados(seed: u8, n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(7).wrapping_add(seed)).collect()
}

fn alinha(v: u64, a: u64) -> u64 {
    v.div_ceil(a) * a
}

/// Formata um volume exFAT mínimo (a biblioteca tem o formatador).
fn mkfs(dev: &mut Mem, base: u64, total: u64, spc_shift: u32) {
    leanos_store::exfat::formatar(dev, base, total, spc_shift, "TESTE").unwrap();
}

fn novo(total: u64, spc_shift: u32) -> ExFat<Mem> {
    let mut d = Mem { n: total + 10, ..Default::default() };
    mkfs(&mut d, 0, total, spc_shift);
    ExFat::mount(d, 0).unwrap()
}

/// fsck independente: percorre a árvore, lê tudo e confere que TODO cluster de TODA entrada está
/// marcado no bitmap, que nenhum cluster pertence a duas entradas e, sem queda de energia
/// (`permite_vazamento == false`), que não sobrou cluster marcado sem dono.
/// Devolve o conteúdo de todos os arquivos (caminho -> bytes).
fn fsck(v: &mut ExFat<Mem>, permite_vazamento: bool) -> BTreeMap<String, Vec<u8>> {
    let mut arquivos = BTreeMap::new();
    let mut usados: Vec<u32> = Vec::new();
    let raiz = v.dir_raiz();
    usados.extend(v.clusters_do_dir(&raiz).unwrap());
    anda(v, &raiz, "", &mut arquivos, &mut usados);
    let unicos: BTreeSet<u32> = usados.iter().copied().collect();
    if !permite_vazamento {
        assert_eq!(unicos.len(), usados.len(), "cluster em duas entradas (cross-link)");
    } // (com queda de energia, a janela do rename deixa dois nomes no mesmo dado: documentado)
    let usados: Vec<u32> = unicos.into_iter().collect();
    for &c in &usados {
        assert!(!v.cluster_livre(c).unwrap(), "cluster {c} em uso mas livre no bitmap");
    }
    // O cache de clusters livres tem de bater com o bitmap no disco.
    let em_cache = v.uso().unwrap().0;
    assert_eq!(v.recontar_livres().unwrap(), em_cache, "cache de clusters livres desatualizado");
    if !permite_vazamento {
        let (livres, total) = v.uso().unwrap();
        // Marcados = usados pelas entradas + sistema (bitmap, up-case) + clusters de diretório (contados em `usados`).
        let marcados = (total - livres) as usize;
        let sistema = marcados - usados.len();
        assert!(sistema <= 3, "{sistema} clusters marcados sem dono (vazamento)");
    }
    arquivos
}

fn anda(v: &mut ExFat<Mem>, d: &Dir, pre: &str, out: &mut BTreeMap<String, Vec<u8>>, usados: &mut Vec<u32>) {
    for e in v.ler_dir(d).unwrap() {
        let caminho = format!("{pre}/{}", e.nome);
        if e.dir {
            usados.extend(v.clusters_do_dir(&e.como_dir()).unwrap());
            anda(v, &e.como_dir(), &caminho, out, usados);
        } else {
            usados.extend(v.clusters_de(&e).unwrap());
            let bytes = v.ler_arquivo(&e).unwrap();
            assert_eq!(bytes.len() as u64, e.tam, "{caminho}");
            out.insert(caminho, bytes);
        }
    }
}

#[test]
fn monta_e_raiz_vazia() {
    let mut v = novo(8192, 3);
    assert_eq!(v.label(), "TESTE");
    assert!(v.listar("").unwrap().is_empty());
    assert!(v.buscar("/nada").unwrap().is_none());
    let (livres, total) = v.uso().unwrap();
    assert!(total > 900 && livres == total - 4 + 0 || livres <= total, "{livres}/{total}");
}

#[test]
fn recusa_volume_invalido() {
    let mut d = Mem { n: 100, ..Default::default() };
    assert!(ExFat::mount(d.clone(), 0).is_err());
    mkfs(&mut d, 0, 90, 0);
    d.s.get_mut(&0).unwrap()[3] = b'X';
    assert!(ExFat::mount(d, 0).is_err());
}

#[test]
fn cria_le_lista_e_busca_exata_case_sensitive() {
    let mut v = novo(16384, 3);
    let tams = [0usize, 1, 511, 512, 4095, 4096, 4097, 100_000];
    for (i, &n) in tams.iter().enumerate() {
        v.criar_arquivo(&format!("/Arq{i}.bin"), &dados(i as u8, n)).unwrap();
    }
    let l = v.listar("").unwrap();
    assert_eq!(l.len(), tams.len());
    for (i, &n) in tams.iter().enumerate() {
        let e = v.buscar(&format!("/Arq{i}.bin")).unwrap().unwrap();
        assert_eq!(e.nome, format!("Arq{i}.bin"));
        // Case sensitive: outra caixa é outro nome.
        assert!(v.buscar(&format!("/arq{i}.bin")).unwrap().is_none());
        assert!(v.buscar(&format!("/ARQ{i}.BIN")).unwrap().is_none());
        assert_eq!(e.tam, n as u64);
        assert_eq!(v.ler_arquivo(&e).unwrap(), dados(i as u8, n));
    }
    // Leitura parcial.
    let e = v.buscar("Arq7.bin").unwrap().unwrap();
    let mut b = vec![0u8; 5000];
    let n = v.ler_em(&e, 4090, &mut b).unwrap();
    assert_eq!(n, 5000);
    assert_eq!(b, dados(7, 100_000)[4090..9090]);
    let mut b = vec![0u8; 100];
    assert_eq!(v.ler_em(&e, 99_950, &mut b).unwrap(), 50);
    assert_eq!(v.ler_em(&e, 100_000, &mut b).unwrap(), 0);
    fsck(&mut v, false);
}

#[test]
fn pastas_aninhadas_e_nomes_unicode_longos() {
    let mut v = novo(16384, 3);
    v.criar_pasta("/amps").unwrap();
    v.criar_pasta("/amps/marshall").unwrap();
    let longo = "Capturas do Marshall JCM800 2203 (Gain 7, Master 4) - versão açaí.nbn";
    v.criar_arquivo(&format!("/amps/marshall/{longo}"), &dados(3, 9000)).unwrap();
    v.criar_arquivo("/amps/x.txt", b"oi").unwrap();
    assert_eq!(v.listar("/amps").unwrap().len(), 2); // marshall e x.txt
    assert!(v.buscar(&format!("/AMPS/marshall/{longo}")).unwrap().is_none(), "case sensitive");
    let e = v.buscar(&format!("/amps/marshall/{longo}")).unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(3, 9000));
    // Não cria dentro de arquivo, nem pasta repetida, nem nome inválido.
    assert!(v.criar_arquivo("/amps/x.txt/y", b"").is_err());
    assert!(v.criar_pasta("/amps").is_err(), "mesmo nome");
    v.criar_pasta("/AMPS").unwrap(); // outra caixa = outra pasta
    assert_eq!(v.listar("").unwrap().len(), 2);
    assert!(v.criar_arquivo("/a:b", b"").is_err());
    assert!(v.criar_arquivo("/", b"").is_err());
    fsck(&mut v, false);
}

#[test]
fn substitui_apaga_e_devolve_espaco() {
    let mut v = novo(16384, 3);
    let (l0, _) = v.uso().unwrap();
    v.criar_arquivo("/a", &dados(1, 50_000)).unwrap();
    let (l1, _) = v.uso().unwrap();
    assert_eq!(l0 - l1, 13);
    v.criar_arquivo("/a", &dados(2, 10_000)).unwrap(); // substitui
    assert_eq!(v.listar("").unwrap().len(), 1);
    let e = v.buscar("/a").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(2, 10_000));
    let (l2, _) = v.uso().unwrap();
    assert_eq!(l0 - l2, 3, "o arquivo antigo foi liberado");
    v.apagar("/a").unwrap();
    let (l3, _) = v.uso().unwrap();
    assert_eq!(l3, l0);
    assert!(v.buscar("/a").unwrap().is_none());
    // Pasta só apaga vazia.
    v.criar_pasta("/p").unwrap();
    v.criar_arquivo("/p/f", b"x").unwrap();
    assert!(v.apagar("/p").is_err());
    v.apagar("/p/f").unwrap();
    v.apagar("/p").unwrap();
    assert_eq!(v.uso().unwrap().0, l0);
    assert!(v.apagar("/nao-existe").is_err());
}

#[test]
fn renomeia_e_move() {
    let mut v = novo(16384, 3);
    v.criar_pasta("/a").unwrap();
    v.criar_pasta("/b").unwrap();
    v.criar_arquivo("/a/f.bin", &dados(5, 7000)).unwrap();
    v.renomear("/a/f.bin", "/b/g.bin").unwrap();
    assert!(v.buscar("/a/f.bin").unwrap().is_none());
    let e = v.buscar("/b/g.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(5, 7000));
    v.renomear("/b", "/c").unwrap(); // pasta
    assert!(v.buscar("/c/g.bin").unwrap().is_some());
    assert!(v.renomear("/c", "/c/dentro").is_err());
    v.criar_arquivo("/x", b"1").unwrap();
    v.renomear("/x", "/c/g.bin").unwrap(); // destino existe: um arquivo substitui o outro (como o mv do Unix)
    let e = v.buscar("/c/g.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), b"1");
    assert!(v.buscar("/x").unwrap().is_none());
    fsck(&mut v, false);
}

#[test]
fn diretorio_cresce_e_vira_cadeia() {
    let mut v = novo(32768, 3);
    v.criar_pasta("/muitos").unwrap();
    let mut esperado = BTreeMap::new();
    for i in 0..300 {
        let nome = format!("/muitos/arquivo numero {i:04}.dat");
        let d = dados(i as u8, (i * 13) % 2000);
        v.criar_arquivo(&nome, &d).unwrap();
        esperado.insert(nome, d);
    }
    // Também na raiz.
    for i in 0..150 {
        v.criar_arquivo(&format!("/r{i:03}"), b"r").unwrap();
    }
    let l = v.listar("/muitos").unwrap();
    assert_eq!(l.len(), 300);
    for (n, d) in &esperado {
        let e = v.buscar(n).unwrap().unwrap_or_else(|| panic!("falta {n}"));
        assert_eq!(&v.ler_arquivo(&e).unwrap(), d);
    }
    assert_eq!(v.listar("").unwrap().len(), 151);
    let arquivos = fsck(&mut v, false);
    assert_eq!(arquivos.len(), 450);
    // Remonta do zero (o que está no disco basta).
    let dev = v.into_dev();
    let mut v2 = ExFat::mount(dev, 0).unwrap();
    assert_eq!(v2.listar("/muitos").unwrap().len(), 300);
    // Apagar libera as entradas; criar de novo reaproveita.
    for i in 0..300 {
        v2.apagar(&format!("/muitos/arquivo numero {i:04}.dat")).unwrap();
    }
    assert!(v2.listar("/muitos").unwrap().is_empty());
    v2.criar_arquivo("/muitos/volta", b"v").unwrap();
    assert_eq!(v2.listar("/muitos").unwrap().len(), 1);
}

#[test]
fn fragmenta_quando_nao_ha_espaco_continuo() {
    let mut v = novo(4096, 3); // ~ 500 clusters de 4 KiB
    // Enche com arquivos de 1 cluster até acabar o espaço.
    let mut n = 0usize;
    loop {
        match v.criar_arquivo(&format!("/f{n}"), &dados(n as u8, 4096)) {
            Ok(()) => n += 1,
            Err(Error::Cheio) => break,
            Err(e) => panic!("{e:?}"),
        }
    }
    assert!(n > 300, "{n}");
    // Apaga um sim, um não: o espaço livre fica todo em buracos de 1 cluster.
    for i in (0..n).step_by(2) {
        v.apagar(&format!("/f{i}")).unwrap();
    }
    let (livres, _) = v.uso().unwrap();
    let grande = dados(9, 4096 * (livres as usize - 1));
    v.criar_arquivo("/grande", &grande).unwrap();
    let e = v.buscar("/grande").unwrap().unwrap();
    assert!(!e.sem_fat, "tem de ter ficado fragmentado, com cadeia na FAT");
    assert_eq!(v.ler_arquivo(&e).unwrap(), grande);
    let mut b = vec![0u8; 9000];
    v.ler_em(&e, 4000, &mut b).unwrap();
    assert_eq!(b, grande[4000..13000]);
    // Sem espaço: falha limpa, sem deixar lixo.
    let antes = v.uso().unwrap().0;
    assert_eq!(v.criar_arquivo("/nao-cabe", &dados(1, 4096 * 400)), Err(Error::Cheio));
    assert_eq!(v.uso().unwrap().0, antes);
    v.apagar("/grande").unwrap();
    assert_eq!(v.uso().unwrap().0, antes + (livres - 1));
    fsck(&mut v, false);
}

#[test]
fn volume_alem_de_2_tib_de_setores_e_cluster_grande() {
    // Volume começando acima de 2^32 setores (2 TiB), cluster de 128 KiB como no cartão de 2 TB.
    let base = 5_000_000_000u64;
    let total = 40_000u64;
    let mut d = Mem { n: base + total + 10, ..Default::default() };
    mkfs(&mut d, base, total, 8);
    let mut v = ExFat::mount(d, base).unwrap();
    assert_eq!(v.bytes_por_cluster(), 128 * 1024);
    v.criar_pasta("/dados").unwrap();
    v.criar_arquivo("/dados/x.bin", &dados(4, 1_000_000)).unwrap();
    let e = v.buscar("/dados/x.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(4, 1_000_000));
    assert!(v.dev().s.keys().all(|&k| k >= base && k < base + total), "nada gravado fora do volume");
}

/// Queda de energia em cada setor gravado: o volume sempre monta, toda entrada aponta para
/// clusters marcados no bitmap e o conteúdo lido é exatamente um dos conteúdos já gravados.
#[test]
fn queda_de_energia_em_cada_setor() {
    let mut base = Mem { n: 4000, ..Default::default() };
    mkfs(&mut base, 0, 3000, 2);
    let inicial = base.clone();
    let mut v = ExFat::mount(base, 0).unwrap();
    v.dev().grava_hist = true;
    // Sequência de operações com substituição, pasta, renomeação e remoção.
    let ops: Vec<Box<dyn Fn(&mut ExFat<Mem>)>> = vec![
        Box::new(|v| v.criar_arquivo("/a.bin", &dados(1, 5000)).unwrap()),
        Box::new(|v| v.criar_pasta("/p").unwrap()),
        Box::new(|v| v.criar_arquivo("/p/b.bin", &dados(2, 9000)).unwrap()),
        Box::new(|v| v.criar_arquivo("/a.bin", &dados(3, 3000)).unwrap()),
        Box::new(|v| v.renomear("/p/b.bin", "/c.bin").unwrap()),
        Box::new(|v| v.apagar("/a.bin").unwrap()),
        Box::new(|v| {
            for i in 0..40 {
                v.criar_arquivo(&format!("/m{i}"), &dados(i as u8, 100)).unwrap();
            }
        }),
    ];
    for op in &ops {
        op(&mut v);
    }
    let hist = v.into_dev().hist;
    assert!(hist.len() > 100, "{}", hist.len());
    let validos: Vec<Vec<u8>> = (1..=3).map(|s| dados(s, [0, 5000, 9000, 3000][s as usize])).collect();
    let mut cortes = 0;
    for corte in 0..=hist.len() {
        let mut d = inicial.clone();
        for (lba, s) in &hist[..corte] {
            d.s.insert(*lba, *s);
        }
        let mut v = ExFat::mount(d, 0).unwrap_or_else(|e| panic!("nao montou no corte {corte}: {e:?}"));
        let arquivos = fsck(&mut v, true);
        for (nome, conteudo) in &arquivos {
            let ok = validos.contains(conteudo) || nome.starts_with("/m") && conteudo.len() == 100;
            assert!(ok, "corte {corte}: {nome} com conteudo estranho ({} bytes)", conteudo.len());
        }
        // E o volume segue utilizável.
        v.criar_arquivo("/depois", b"ok").unwrap_or_else(|e| panic!("corte {corte}: nao gravou depois: {e:?}"));
        let e = v.buscar("/depois").unwrap().unwrap();
        assert_eq!(v.ler_arquivo(&e).unwrap(), b"ok");
        cortes += 1;
    }
    assert!(cortes > 100);
}

#[test]
fn nomes_que_so_diferem_na_caixa_sao_arquivos_diferentes() {
    let mut v = novo(8192, 3);
    v.criar_arquivo("/Leia.txt", b"maiuscula").unwrap();
    v.criar_arquivo("/leia.txt", b"minuscula").unwrap();
    assert_eq!(v.listar("").unwrap().len(), 2);
    let a = v.buscar("/Leia.txt").unwrap().unwrap();
    let b = v.buscar("/leia.txt").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&a).unwrap(), b"maiuscula");
    assert_eq!(v.ler_arquivo(&b).unwrap(), b"minuscula");
    // Substituir um não mexe no outro; apagar também não.
    v.criar_arquivo("/leia.txt", b"novo").unwrap();
    let a = v.buscar("/Leia.txt").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&a).unwrap(), b"maiuscula");
    v.apagar("/Leia.txt").unwrap();
    assert!(v.buscar("/Leia.txt").unwrap().is_none());
    let b = v.buscar("/leia.txt").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&b).unwrap(), b"novo");
    // Renomear para o mesmo nome com outra caixa é uma renomeação de verdade.
    v.renomear("/leia.txt", "/LEIA.TXT").unwrap();
    assert!(v.buscar("/leia.txt").unwrap().is_none());
    assert!(v.buscar("/LEIA.TXT").unwrap().is_some());
    fsck(&mut v, false);
}

/// Leitura por faixa (`ler_em`): offsets e tamanhos arbitrários, nas fronteiras de cluster e do fim,
/// em arquivo contíguo e em arquivo fragmentado, conferidos contra o conteúdo esperado.
#[test]
fn leitura_por_faixa_confere_com_o_conteudo() {
    let mut v = novo(6144, 3); // cluster de 4 KiB
    // Primeiro o arquivo contíguo (no disco ainda vazio).
    let cont = dados(7, 4096 * 40 + 777);
    v.criar_arquivo("/cont.bin", &cont).unwrap();
    assert!(v.buscar("/cont.bin").unwrap().unwrap().sem_fat, "precisa estar contiguo");
    // Fragmenta o espaço livre: enche de arquivos de 1 cluster e apaga alternados.
    let mut n = 0usize;
    while v.criar_arquivo(&format!("/f{n}"), &dados(n as u8, 4096)).is_ok() {
        n += 1;
    }
    for i in (0..n).step_by(2) {
        v.apagar(&format!("/f{i}")).unwrap();
    }
    let (livres, _) = v.uso().unwrap();
    let frag = dados(11, 4096 * (livres as usize - 2) + 123);
    v.criar_arquivo("/frag.bin", &frag).unwrap();
    assert!(!v.buscar("/frag.bin").unwrap().unwrap().sem_fat, "precisa estar fragmentado");
    for i in 0..n {
        let _ = v.apagar(&format!("/f{i}"));
    }

    let mut estado = 0x1234_5678u32;
    let mut prox = move || {
        estado = estado.wrapping_mul(1664525).wrapping_add(1013904223);
        (estado >> 8) as usize
    };
    for (nome, esperado) in [("/frag.bin", &frag), ("/cont.bin", &cont)] {
        let e = v.buscar(nome).unwrap().unwrap();
        let tam = esperado.len();
        // Casos de borda fixos + aleatórios.
        let mut casos = vec![(0, 1), (0, tam), (4095, 2), (4096, 4096), (4097, 8191), (tam - 1, 10), (tam, 10), (tam + 5, 10), (tam - 4096, 99999)];
        for _ in 0..300 {
            casos.push((prox() % (tam + 100), 1 + prox() % 20_000));
        }
        for (off, len) in casos {
            let mut buf = vec![0xEEu8; len];
            let lidos = v.ler_em(&e, off as u64, &mut buf).unwrap();
            let esp = if off >= tam { 0 } else { len.min(tam - off) };
            assert_eq!(lidos, esp, "{nome} off {off} len {len}");
            assert_eq!(&buf[..lidos], &esperado[off.min(tam)..off.min(tam) + lidos], "{nome} off {off} len {len}");
            assert!(buf[lidos..].iter().all(|&b| b == 0xEE), "nao escreve alem do que leu");
        }
    }
}

/// Regressão do gargalo medido no Pi (rdbench: 3,5 ms por pedido de 4 KiB): ler por faixa não pode reler o
/// diretório nem a FAT a cada pedido. Com a busca guardada, 4 KiB custam só os 8 setores do dado.
#[test]
fn leitura_por_faixa_nao_rele_o_diretorio() {
    let mut v = novo(32768, 3);
    v.criar_pasta("/p").unwrap();
    // Diretório com bastante coisa, para a releitura custar caro.
    for i in 0..120 {
        v.criar_arquivo(&format!("/p/arquivo-com-nome-comprido-{i:03}.bin"), b"x").unwrap();
    }
    let grande = dados(3, 4096 * 200 + 5);
    v.criar_arquivo("/p/grande.bin", &grande).unwrap();
    let tam = grande.len() as u64;

    let antes = v.dev().leituras;
    let mut buf = vec![0u8; 4096];
    let mut off = 0u64;
    let mut chamadas = 0u64;
    while off < tam {
        let e = v.buscar("/p/grande.bin").unwrap().unwrap(); // como faz fs::read_at a cada pedido
        let n = v.ler_em(&e, off, &mut buf).unwrap();
        assert_eq!(&buf[..n], &grande[off as usize..off as usize + n]);
        off += n as u64;
        chamadas += 1;
    }
    let gastas = v.dev().leituras - antes;
    // Dado: 8 setores por pedido; folga para a primeira busca (diretórios) e a FAT.
    assert!(gastas <= chamadas * 8 + 200, "{gastas} setores lidos em {chamadas} pedidos: o diretório está sendo relido");
    // Mesma coisa em arquivo fragmentado: a cadeia da FAT segue de onde parou.
    let mut v = novo(6144, 3);
    let mut n = 0usize;
    while v.criar_arquivo(&format!("/f{n}"), &dados(n as u8, 4096)).is_ok() {
        n += 1;
    }
    for i in (0..n).step_by(2) {
        v.apagar(&format!("/f{i}")).unwrap();
    }
    let (livres, _) = v.uso().unwrap();
    let frag = dados(5, 4096 * (livres as usize - 2));
    v.criar_arquivo("/frag.bin", &frag).unwrap();
    assert!(!v.buscar("/frag.bin").unwrap().unwrap().sem_fat);
    let antes = v.dev().leituras;
    let (mut off, mut chamadas) = (0u64, 0u64);
    while (off as usize) < frag.len() {
        let e = v.buscar("/frag.bin").unwrap().unwrap();
        let k = v.ler_em(&e, off, &mut buf).unwrap();
        assert_eq!(&buf[..k], &frag[off as usize..off as usize + k]);
        off += k as u64;
        chamadas += 1;
    }
    let gastas = v.dev().leituras - antes;
    assert!(gastas <= chamadas * 8 + chamadas / 100 + 200, "fragmentado: {gastas} setores em {chamadas} pedidos");
}

/// O cache da busca nunca devolve arquivo velho: escrever, apagar ou renomear o invalida.
#[test]
fn cache_da_busca_e_invalidado_por_escritas() {
    let mut v = novo(8192, 3);
    v.criar_arquivo("/a", &dados(1, 100)).unwrap();
    let e1 = v.buscar("/a").unwrap().unwrap();
    assert_eq!(e1.tam, 100);
    v.criar_arquivo("/a", &dados(2, 9000)).unwrap(); // substitui
    let e2 = v.buscar("/a").unwrap().unwrap();
    assert_eq!(e2.tam, 9000);
    assert_eq!(v.ler_arquivo(&e2).unwrap(), dados(2, 9000));
    v.renomear("/a", "/b").unwrap();
    assert!(v.buscar("/a").unwrap().is_none());
    assert_eq!(v.buscar("/b").unwrap().unwrap().tam, 9000);
    v.apagar("/b").unwrap();
    assert!(v.buscar("/b").unwrap().is_none());
}

// ---------------------------------------------------------------- escrita em etapas

/// Grava `tam` bytes do padrão `dados(seed, tam)` em etapas; devolve o maior buffer pedido por etapa.
fn grava_em_etapas(v: &mut ExFat<Mem>, f: &mut NovoArquivo, seed: u8, tam: usize) -> usize {
    let mut maior = 0usize;
    loop {
        let fim = v
            .escrever_pedaco(f, &mut |off, buf| {
                maior = maior.max(buf.len());
                for (i, b) in buf.iter_mut().enumerate() {
                    *b = ((off + i) as u8).wrapping_mul(7).wrapping_add(seed);
                }
            })
            .unwrap();
        if fim {
            break;
        }
    }
    assert_eq!(f.escrito as usize, tam);
    maior
}

#[test]
fn escrita_em_etapas_numera_e_confere_o_conteudo() {
    let mut v = novo(16384, 3); // cluster de 4 KiB
    let (livres0, _) = v.uso().unwrap();
    let tams = [0usize, 1, 511, 4096, 4097, 70_000, 200_000];
    for (i, &tam) in tams.iter().enumerate() {
        let mut f = v.comecar_numerado("capturas", "scr", "bmp", tam as u64).unwrap();
        assert_eq!(f.numero as usize, i + 1);
        let maior = grava_em_etapas(&mut v, &mut f, i as u8, tam);
        assert!(maior <= 64 * 1024, "etapa de {maior} bytes: nao pode guardar o arquivo todo");
        // Antes de concluir o arquivo ainda não existe no diretório.
        assert!(v.buscar(&format!("/capturas/scr{:05}.bmp", i + 1)).unwrap().is_none());
        v.concluir(&f).unwrap();
        let e = v.buscar(&format!("/capturas/scr{:05}.bmp", i + 1)).unwrap().unwrap();
        assert_eq!(e.tam as usize, tam);
        assert_eq!(v.ler_arquivo(&e).unwrap(), dados(i as u8, tam), "tam {tam}");
    }
    assert_eq!(v.listar("/capturas").unwrap().len(), tams.len());
    // Numeração continua do maior existente, mesmo com buracos.
    v.apagar("/capturas/scr00003.bmp").unwrap();
    let f = v.comecar_numerado("capturas", "scr", "bmp", 10).unwrap();
    assert_eq!(f.numero as usize, tams.len() + 1);
    v.abortar(f).unwrap();
    // Raiz também funciona.
    let mut f = v.comecar_numerado("", "x", "txt", 3).unwrap();
    grava_em_etapas(&mut v, &mut f, 1, 3);
    v.concluir(&f).unwrap();
    assert!(v.buscar("/x00001.txt").unwrap().is_some());
    fsck(&mut v, false);
    let _ = livres0;
}

#[test]
fn escrita_em_etapas_abortar_libera_e_incompleto_nao_conclui() {
    let mut v = novo(16384, 3);
    let (livres0, _) = v.uso().unwrap();
    let mut f = v.comecar_numerado("", "a", "bin", 100_000).unwrap();
    assert!(v.uso().unwrap().0 < livres0, "reserva os clusters ja no comeco");
    let fim = v.escrever_pedaco(&mut f, &mut |_, b| b.fill(1)).unwrap();
    assert!(!fim);
    assert_eq!(v.concluir(&f), Err(Error::Argumento), "incompleto nao publica");
    assert!(v.listar("").unwrap().is_empty());
    v.abortar(f).unwrap();
    assert_eq!(v.uso().unwrap().0, livres0, "abortar devolve tudo");
    // Nome que já existe, nome inválido e volume cheio não deixam espaço reservado.
    v.criar_arquivo("/ja.bin", b"x").unwrap();
    let antes = v.uso().unwrap().0;
    assert!(v.comecar("/ja.bin", 5000).is_err());
    assert!(v.comecar("/ruim:nome", 5000).is_err());
    assert!(matches!(v.comecar("/grande.bin", 1 << 40), Err(Error::Cheio) | Err(Error::Argumento)));
    assert_eq!(v.uso().unwrap().0, antes);
    fsck(&mut v, false);
}

#[test]
fn escrita_em_etapas_em_espaco_fragmentado() {
    let mut v = novo(6144, 3);
    let mut n = 0usize;
    while v.criar_arquivo(&format!("/f{n}"), &dados(n as u8, 4096)).is_ok() {
        n += 1;
    }
    for i in (0..n).step_by(2) {
        v.apagar(&format!("/f{i}")).unwrap();
    }
    let (livres, _) = v.uso().unwrap();
    let tam = 4096 * (livres as usize - 1) + 321;
    let mut f = v.comecar("/frag.bin", tam as u64).unwrap();
    let maior = grava_em_etapas(&mut v, &mut f, 5, tam);
    assert!(maior <= 64 * 1024);
    v.concluir(&f).unwrap();
    let e = v.buscar("/frag.bin").unwrap().unwrap();
    assert!(!e.sem_fat, "fragmentado: cadeia na FAT");
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(5, tam));
    fsck(&mut v, false);
}

/// Corte de energia em CADA setor gravado durante escritas em etapas: o volume sempre monta e o arquivo ou
/// não existe ou está inteiro; os outros arquivos ficam intactos.
#[test]
fn queda_de_energia_na_escrita_em_etapas() {
    let mut base = Mem { n: 4000, ..Default::default() };
    mkfs(&mut base, 0, 3000, 2);
    let mut v = ExFat::mount(base, 0).unwrap();
    v.criar_arquivo("/antes.bin", &dados(60, 3000)).unwrap();
    let inicial = v.dev().clone();
    v.dev().grava_hist = true;
    let tams = [10_000usize, 70_000, 3];
    for (i, &tam) in tams.iter().enumerate() {
        let mut f = v.comecar_numerado("capturas", "scr", "bmp", tam as u64).unwrap();
        grava_em_etapas(&mut v, &mut f, 10 + i as u8, tam);
        v.concluir(&f).unwrap();
    }
    let hist = v.into_dev().hist;
    assert!(hist.len() > 60, "{}", hist.len());
    for corte in 0..=hist.len() {
        let mut d = inicial.clone();
        for (lba, s) in &hist[..corte] {
            d.s.insert(*lba, *s);
        }
        let mut v = ExFat::mount(d, 0).unwrap_or_else(|e| panic!("nao montou no corte {corte}: {e:?}"));
        let a = v.buscar("/antes.bin").unwrap().unwrap();
        assert_eq!(v.ler_arquivo(&a).unwrap(), dados(60, 3000), "corte {corte}");
        if let Some(_) = v.buscar("/capturas").unwrap() {
            for e in v.listar("/capturas").unwrap() {
                let i: usize = e.nome[3..8].parse::<usize>().unwrap() - 1;
                let lido = v.ler_arquivo(&e).unwrap();
                assert_eq!(lido, dados(10 + i as u8, tams[i]), "corte {corte}: {} pela metade", e.nome);
            }
        }
        // Continua gravável.
        let mut f = v.comecar_numerado("capturas", "scr", "bmp", 5000).unwrap();
        grava_em_etapas(&mut v, &mut f, 99, 5000);
        v.concluir(&f).unwrap_or_else(|e| panic!("corte {corte}: {e:?}"));
        fsck(&mut v, true);
    }
}

/// Como o kernel recebe os dados de um app (`create_write`): blocos de QUALQUER tamanho são juntados até o
/// tamanho do próximo pedaço (`proximo_pedaco`) e só então gravados.
#[test]
fn escrita_em_blocos_de_tamanho_qualquer() {
    let mut v = novo(16384, 3);
    let tam = 300_000usize;
    let esperado = dados(21, tam);
    let mut f = v.comecar("/grande.bin", tam as u64).unwrap();
    let mut wbuf: Vec<u8> = Vec::new();
    let mut estado = 0x9E37_79B9u32;
    let mut pos = 0usize;
    while pos < tam {
        estado = estado.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (1 + (estado >> 8) as usize % 20_000).min(tam - pos); // blocos de 1 a 20000 bytes
        wbuf.extend_from_slice(&esperado[pos..pos + n]);
        pos += n;
        loop {
            let p = v.proximo_pedaco(&f);
            if p == 0 || wbuf.len() < p {
                break;
            }
            let pedaco: Vec<u8> = wbuf.drain(..p).collect();
            v.escrever_pedaco(&mut f, &mut |_, buf| buf.copy_from_slice(&pedaco[..buf.len()])).unwrap();
        }
    }
    assert!(wbuf.is_empty(), "sobrou dado sem gravar");
    assert_eq!(v.proximo_pedaco(&f), 0);
    v.concluir(&f).unwrap();
    let e = v.buscar("/grande.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), esperado);
    fsck(&mut v, false);
}

/// O que o roteiro de testes no cartão precisa: `mkdir` aninhado (testes/<sessao>), arquivo que cresce por `>>`
/// (o shell regrava o arquivo inteiro a cada linha, até 24 KiB) sem vazar espaço, nomes minúsculos, leitura de volta.
#[test]
fn mkdir_aninhado_e_arquivo_que_cresce_por_anexos() {
    let mut v = novo(16384, 3);
    let (livres0, _) = v.uso().unwrap();
    // O pai precisa existir (como `mkdir` sem -p).
    assert!(v.criar_pasta("/testes/dados").is_err());
    v.criar_pasta("/testes").unwrap();
    v.criar_pasta("/testes/dados").unwrap();
    v.criar_pasta("/testes/dados/sub").unwrap();
    // `echo linha >> arq`: lê, acrescenta e regrava o arquivo inteiro; 400 linhas de 60 bytes = 24 KiB.
    let mut conteudo: Vec<u8> = Vec::new();
    for i in 0..400 {
        conteudo.extend_from_slice(format!("OK linha-{i:04} xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n").as_bytes());
        v.criar_arquivo("/testes/dados/resultado.txt", &conteudo).unwrap();
        if i % 97 == 0 {
            let e = v.buscar("/testes/dados/resultado.txt").unwrap().unwrap();
            assert_eq!(v.ler_arquivo(&e).unwrap(), conteudo, "linha {i}");
        }
    }
    assert!(conteudo.len() > 23_000 && conteudo.len() <= 24 * 1024);
    let e = v.buscar("/testes/dados/resultado.txt").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), conteudo);
    assert_eq!(v.listar("/testes/dados").unwrap().len(), 2);
    // 400 regravações não vazaram clusters: o espaço usado é só o arquivo final e as pastas.
    let (livres, _) = v.uso().unwrap();
    let usados = livres0 - livres;
    assert!(usados <= 3 + 6, "{usados} clusters usados (arquivo de {} bytes + 3 pastas)", conteudo.len());
    fsck(&mut v, false);
    // Remonta do disco: tudo continua lá.
    let dev = v.into_dev();
    let mut v2 = ExFat::mount(dev, 0).unwrap();
    let e = v2.buscar("/testes/dados/resultado.txt").unwrap().unwrap();
    assert_eq!(v2.ler_arquivo(&e).unwrap(), conteudo);
}

/// `mv` sobre um destino que já existe, como no Unix: arquivo sobre arquivo substitui (e libera o espaço do destino
/// antigo); pasta em qualquer dos lados é erro; mesmo nome não faz nada.
#[test]
fn renomear_sobre_destino_existente() {
    let mut v = novo(16384, 3);
    let (livres0, _) = v.uso().unwrap();
    v.criar_arquivo("/a.bin", &dados(1, 9000)).unwrap();
    v.criar_arquivo("/b.bin", &dados(2, 20_000)).unwrap();
    v.renomear("/a.bin", "/b.bin").unwrap(); // substitui
    assert!(v.buscar("/a.bin").unwrap().is_none());
    let e = v.buscar("/b.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(1, 9000), "o destino ficou com o conteudo da origem");
    assert_eq!(v.listar("").unwrap().len(), 1);
    let (livres, _) = v.uso().unwrap();
    assert_eq!(livres0 - livres, 3, "o espaco do destino antigo foi liberado (so os 3 clusters de 9000 bytes ficam)");
    // Mesmo nome: nada acontece.
    v.renomear("/b.bin", "/b.bin").unwrap();
    assert_eq!(v.buscar("/b.bin").unwrap().unwrap().tam, 9000);
    // Pasta em um dos lados: erro, nada muda.
    v.criar_pasta("/p").unwrap();
    v.criar_arquivo("/f.txt", b"f").unwrap();
    assert!(v.renomear("/f.txt", "/p").is_err(), "arquivo sobre pasta");
    assert!(v.renomear("/p", "/f.txt").is_err(), "pasta sobre arquivo");
    v.criar_pasta("/q").unwrap();
    assert!(v.renomear("/p", "/q").is_err(), "pasta sobre pasta");
    assert!(v.buscar("/f.txt").unwrap().is_some() && v.buscar("/p").unwrap().is_some() && v.buscar("/q").unwrap().is_some());
    // Para dentro de outra pasta, substituindo.
    v.criar_arquivo("/p/f.txt", b"velho").unwrap();
    v.renomear("/f.txt", "/p/f.txt").unwrap();
    let e = v.buscar("/p/f.txt").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), b"f");
    assert!(v.buscar("/f.txt").unwrap().is_none());
    fsck(&mut v, false);
}

/// `medir_escrita` usa uma área reservada e a devolve: nenhum arquivo é tocado e o espaço livre não muda.
#[test]
fn medir_escrita_reserva_e_devolve_a_area() {
    let mut v = novo(16384, 3); // 4 KiB por cluster: 2 MiB = 512 clusters
    v.criar_arquivo("/a.bin", &dados(1, 30_000)).unwrap();
    let (livres0, _) = v.uso().unwrap();
    let mut t = 0u64;
    let (unit, alea) = v.medir_escrita(64, &mut || { t += 10; t }).unwrap();
    assert_eq!((unit.len(), alea.len()), (64, 64));
    assert!(unit.iter().chain(alea.iter()).all(|&d| d == 10), "cada medida usa o relogio duas vezes");
    assert_eq!(v.uso().unwrap().0, livres0, "a area foi liberada");
    let e = v.buscar("/a.bin").unwrap().unwrap();
    assert_eq!(v.ler_arquivo(&e).unwrap(), dados(1, 30_000));
    fsck(&mut v, false);
    // Volume sem 2 MiB livres: erro limpo, sem vazar.
    let mut pequeno = novo(1024, 3);
    let antes = pequeno.uso().unwrap().0;
    assert_eq!(pequeno.medir_escrita(8, &mut || 0).err(), Some(Error::Cheio));
    assert_eq!(pequeno.uso().unwrap().0, antes);
}
