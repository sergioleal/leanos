//! Testes no host: pacote, log, queda de energia, corrupção, cartões enormes.

use leanos_store::Error;
use leanos_store::block::{BlockDev, SETOR};
use leanos_store::log::Log;
use leanos_store::pkg::{Package, build::Builder, kind};
use leanos_store::region::Layout;
use std::collections::{BTreeMap, HashMap};

/// Dispositivo esparso em memória (serve para LBAs acima de 2^32) que registra cada setor
/// gravado, para simular queda de energia depois de N setores.
#[derive(Clone, Default)]
struct Mem {
    setores: HashMap<u64, [u8; SETOR]>,
    n: u64,
    /// Histórico de gravações de setor, na ordem: (lba, conteúdo).
    hist: Vec<(u64, [u8; SETOR])>,
    gravando_hist: bool,
}

impl Mem {
    fn novo(n: u64) -> Self {
        Mem { n, ..Default::default() }
    }
}

impl BlockDev for Mem {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        if lba >= self.n {
            return Err(Error::Io);
        }
        *buf = self.setores.get(&lba).copied().unwrap_or([0; SETOR]);
        Ok(())
    }
    fn write(&mut self, lba: u64, d: &[u8]) -> Result<(), Error> {
        assert!(d.len() % SETOR == 0 && !d.is_empty());
        for (i, c) in d.chunks(SETOR).enumerate() {
            let l = lba + i as u64;
            if l >= self.n {
                return Err(Error::Io);
            }
            let mut s = [0u8; SETOR];
            s.copy_from_slice(c);
            self.setores.insert(l, s);
            if self.gravando_hist {
                self.hist.push((l, s));
            }
        }
        Ok(())
    }
    fn sectors(&self) -> u64 {
        self.n
    }
}

fn dados(seed: u8, n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

// ---------------------------------------------------------------- pacote

#[test]
fn pacote_ida_e_volta() {
    let mut b = Builder::new();
    let itens: Vec<(String, u16, Vec<u8>)> = vec![
        ("amps/Marshall JCM800.nbn".into(), kind::NAM, dados(1, 70_000)),
        ("irs/cab 4x12.wav".into(), kind::IR, dados(2, 9_000)),
        ("icones/amp.raw".into(), kind::ICONE, dados(3, 1)),
        ("presets/Opus/Piano/Piano.vstb".into(), kind::PRESET, dados(4, 5000)),
        ("vazio".into(), kind::BLOB, vec![]),
        ("ação/ü.bin".into(), kind::BLOB, dados(5, 4096)),
    ];
    for (n, k, d) in &itens {
        b.add(n, *k, d.clone()).unwrap();
    }
    assert!(b.add("vazio", 0, vec![]).is_err(), "nome repetido");
    let bytes = b.build();
    let p = Package::parse(&bytes).unwrap();
    assert_eq!(p.len(), itens.len());
    p.verify().unwrap();
    for (n, k, d) in &itens {
        let e = p.get(n).unwrap_or_else(|| panic!("falta {n}"));
        assert_eq!(e.dados, &d[..]);
        assert_eq!(e.kind, *k);
        // Blobs começam alinhados a 4096 dentro do pacote.
        let off = e.dados.as_ptr() as usize - bytes.as_ptr() as usize;
        assert_eq!(off % 4096, 0, "{n}");
    }
    assert!(p.get("nao existe").is_none());
    // Ordem alfabética, determinismo.
    let nomes: Vec<&str> = p.iter().map(|e| e.nome).collect();
    let mut o = nomes.clone();
    o.sort();
    assert_eq!(nomes, o);
    let mut b2 = Builder::new();
    for (n, k, d) in itens.iter().rev() {
        b2.add(n, *k, d.clone()).unwrap();
    }
    assert_eq!(b2.build(), bytes);
}

#[test]
fn pacote_vazio() {
    let bytes = Builder::new().build();
    let p = Package::parse(&bytes).unwrap();
    assert!(p.is_empty());
    p.verify().unwrap();
}

#[test]
fn pacote_detecta_corrupcao() {
    let mut b = Builder::new();
    b.add("a", 0, dados(1, 6000)).unwrap();
    b.add("b", 0, dados(2, 6000)).unwrap();
    let bytes = b.build();
    // Qualquer byte do cabeçalho/índice/nomes alterado é recusado no parse.
    let data_off = u64::from_le_bytes(bytes[40..48].try_into().unwrap()) as usize;
    let str_fim = u64::from_le_bytes(bytes[24..32].try_into().unwrap()) as usize
        + u64::from_le_bytes(bytes[32..40].try_into().unwrap()) as usize;
    // (O preenchimento entre o fim dos nomes e o início dos dados não é coberto por CRC.)
    for i in (0..64).chain(4096..str_fim) {
        let mut c = bytes.clone();
        c[i] ^= 0x01;
        assert!(Package::parse(&c).is_err(), "byte {i} passou");
    }
    // Byte de dado: parse passa (não lê os dados), verify acusa.
    let mut c = bytes.clone();
    c[data_off + 10] ^= 0x80;
    let p = Package::parse(&c).unwrap();
    assert_eq!(p.verify(), Err(Error::Crc));
    assert!(!p.get("a").unwrap().crc_ok());
    assert!(p.get("b").unwrap().crc_ok());
    // Truncado.
    assert!(Package::parse(&bytes[..bytes.len() - 1]).is_err());
    assert!(Package::parse(&bytes[..100]).is_err());
    assert!(Package::parse(&[]).is_err());
}

// ---------------------------------------------------------------- região

#[test]
fn regiao_pacote_no_cartao_de_2tb() {
    // Cartão de 2 TB: ~3,9 bilhões de setores; a região fica no fim, acima de 2^31.
    let setores_2tb: u64 = 2_000_000_000_000 / 512;
    assert!(setores_2tb > (1 << 31) && setores_2tb < (1 << 32));
    let inicio = setores_2tb - 100_000;
    let mut dev = Mem::novo(setores_2tb);
    let pkg_set = 2000u64;
    let half = 64;
    let l = Layout::format(&mut dev, inicio, 100_000, pkg_set, half).unwrap();
    assert_eq!(Layout::read(&mut dev, inicio).unwrap(), l);

    let mut b = Builder::new();
    b.add("amps/x.nbn", kind::NAM, dados(9, 300_000)).unwrap();
    let bytes = b.build();
    l.grava_pacote(&mut dev, &bytes).unwrap();
    let lido = l.carrega_pacote(&mut dev).unwrap();
    assert_eq!(lido, bytes);
    Package::parse(&lido).unwrap().verify().unwrap();

    // Log no mesmo cartão, em LBA > 2^31.
    Log::format(&mut dev, l.log_lba, half).unwrap();
    let mut log = Log::open(dev, l.log_lba, half).unwrap();
    log.put(b"preset/a", b"valor").unwrap();
    assert_eq!(log.get(b"preset/a").unwrap().unwrap(), b"valor");
    assert!(log.dev().setores.keys().all(|&k| k < setores_2tb));
    assert!(log.dev().setores.len() < 3000, "esparso: nada gravado fora da região");
}

#[test]
fn regiao_pacote_nao_cabe_ou_superbloco_ruim() {
    let mut dev = Mem::novo(10_000);
    assert!(Layout::format(&mut dev, 0, 100, 1000, 64).is_err());
    assert_eq!(Layout::read(&mut dev, 0), Err(Error::Formato));
    let l = Layout::format(&mut dev, 0, 10_000, 100, 64).unwrap();
    let mut b = Builder::new();
    b.add("g", 0, vec![0; 100 * 512]).unwrap();
    assert_eq!(l.grava_pacote(&mut dev, &b.build()), Err(Error::Cheio));
    // Superbloco corrompido.
    dev.setores.get_mut(&0).unwrap()[9] ^= 1;
    assert_eq!(Layout::read(&mut dev, 0), Err(Error::Crc));
}

#[test]
fn gravacao_do_pacote_interrompida_nunca_deixa_pacote_pela_metade() {
    let mut dev = Mem::novo(5000);
    let l = Layout::format(&mut dev, 0, 5000, 600, 64).unwrap();
    let mut b = Builder::new();
    b.add("a", 0, dados(1, 50_000)).unwrap();
    let novo = b.build();
    let mut b = Builder::new();
    b.add("velho", 0, dados(7, 20_000)).unwrap();
    let velho = b.build();
    l.grava_pacote(&mut dev, &velho).unwrap();

    let mut gravando = dev.clone();
    gravando.gravando_hist = true;
    l.grava_pacote(&mut gravando, &novo).unwrap();
    for corte in 0..=gravando.hist.len() {
        let mut d = dev.clone();
        for (lba, s) in &gravando.hist[..corte] {
            d.setores.insert(*lba, *s);
        }
        match l.carrega_pacote(&mut d) {
            Ok(p) => assert!(p == novo || p == velho, "pacote pela metade no corte {corte}"),
            Err(_) => {} // "sem pacote" é aceitável durante a instalação
        }
    }
}

// ---------------------------------------------------------------- log

const HALF: u64 = 40;

fn log_novo() -> Log<Mem> {
    let mut d = Mem::novo(1000);
    Log::format(&mut d, 100, HALF).unwrap();
    Log::open(d, 100, HALF).unwrap()
}

#[test]
fn log_basico_recuperacao_e_apagar() {
    let mut log = log_novo();
    assert!(log.is_empty());
    log.put(b"preset/a", &dados(1, 3000)).unwrap();
    log.put(b"preset/b", b"b1").unwrap();
    log.put(b"preset/b", b"b2").unwrap();
    log.put(b"estado/ultimo", b"x").unwrap();
    log.delete(b"estado/ultimo").unwrap();
    assert_eq!(log.get(b"preset/b").unwrap().unwrap(), b"b2");
    assert_eq!(log.get(b"estado/ultimo").unwrap(), None);
    assert_eq!(log.chaves_com_prefixo(b"preset/").count(), 2);

    let dev = log.into_dev();
    let mut r = Log::open(dev, 100, HALF).unwrap();
    assert_eq!(r.info.registros, 5);
    assert!(!r.info.descartou_cauda);
    assert_eq!(r.len(), 2);
    assert_eq!(r.get(b"preset/a").unwrap().unwrap(), dados(1, 3000));
    assert_eq!(r.get(b"preset/b").unwrap().unwrap(), b"b2");
    // Continua a escrever depois de recuperar.
    r.put(b"preset/c", b"c").unwrap();
    assert_eq!(r.proximo_seq(), 7);
}

#[test]
fn log_compacta_sozinho_e_sobrevive_a_muitas_epocas() {
    let mut log = log_novo();
    let mut modelo: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    for i in 0..300u32 {
        let k = format!("k{}", i % 7).into_bytes();
        let v = dados(i as u8, 100 + (i as usize * 37) % 1200);
        log.put(&k, &v).unwrap();
        modelo.insert(k, v);
        if i % 11 == 0 {
            let k = format!("k{}", (i / 11) % 7).into_bytes();
            log.delete(&k).unwrap();
            modelo.remove(&k);
        }
    }
    assert!(log.info.epoca >= 1);
    let dev = log.into_dev();
    let mut r = Log::open(dev, 100, HALF).unwrap();
    assert!(r.info.epoca > 3, "deve ter compactado várias vezes");
    assert_eq!(r.len(), modelo.len());
    for (k, v) in &modelo {
        assert_eq!(&r.get(k).unwrap().unwrap(), v);
    }
}

#[test]
fn log_cheio_quando_os_vivos_nao_cabem() {
    let mut log = log_novo();
    // Cada valor ~ 8 setores; a metade tem 39 setores úteis.
    let mut cheio = false;
    for i in 0..10 {
        match log.put(format!("k{i}").as_bytes(), &dados(i, 3800)) {
            Ok(()) => {}
            Err(Error::Cheio) => {
                cheio = true;
                break;
            }
            Err(e) => panic!("{e:?}"),
        }
    }
    assert!(cheio);
    // Estado anterior preservado e ainda utilizável.
    assert!(log.len() >= 3);
    log.delete(b"k0").unwrap();
    log.put(b"novo", b"ok").unwrap();
    assert_eq!(log.get(b"novo").unwrap().unwrap(), b"ok");
}

#[test]
fn log_argumentos_invalidos() {
    let mut log = log_novo();
    assert_eq!(log.put(b"", b"x"), Err(Error::Argumento));
    assert_eq!(log.put(&[b'a'; 2000], b"x"), Err(Error::Argumento));
    log.delete(b"nao existe").unwrap();
    assert_eq!(log.proximo_seq(), 1, "apagar o que não existe não grava nada");
}

#[test]
fn log_detecta_corrupcao_de_crc() {
    let mut log = log_novo();
    log.put(b"a", &dados(1, 2000)).unwrap();
    log.put(b"b", &dados(2, 2000)).unwrap();
    log.put(b"c", &dados(3, 2000)).unwrap();
    let mut dev = log.into_dev();
    // Cada registro ocupa 5 setores: a(101..106) b(106..111) c(111..116). Corrompe um byte de b.
    let alvo = 106 + 2;
    dev.setores.get_mut(&alvo).unwrap()[7] ^= 0x10;
    let mut r = Log::open(dev.clone(), 100, HALF).unwrap();
    assert!(r.info.descartou_cauda);
    assert_eq!(r.info.registros, 1);
    assert_eq!(r.get(b"a").unwrap().unwrap(), dados(1, 2000));
    assert!(!r.contem(b"b") && !r.contem(b"c"));

    // Corrupção DEPOIS de recuperar: get recusa em vez de devolver lixo.
    let mut ok = Log::open(
        {
            let mut d = dev.clone();
            d.setores.get_mut(&alvo).unwrap()[7] ^= 0x10; // desfaz
            d
        },
        100,
        HALF,
    )
    .unwrap();
    assert_eq!(ok.len(), 3);
    ok.dev().setores.get_mut(&(111 + 1)).unwrap()[0] ^= 1;
    assert_eq!(ok.get(b"c"), Err(Error::Crc));
    assert!(ok.get(b"a").is_ok());
}

/// Executa `ops` num log novo e devolve (histórico de setores, estado após cada op, fim de cada
/// op em número de setores gravados). `estado[0]` = vazio.
type Estado = BTreeMap<Vec<u8>, Vec<u8>>;

fn roda(ops: &[(Vec<u8>, Option<Vec<u8>>)]) -> (Mem, Vec<(u64, [u8; SETOR])>, Vec<Estado>, Vec<usize>) {
    let mut d = Mem::novo(1000);
    Log::format(&mut d, 100, HALF).unwrap();
    let base = d.clone();
    d.gravando_hist = true;
    let mut log = Log::open(d, 100, HALF).unwrap();
    let mut est: Estado = BTreeMap::new();
    let mut estados = vec![est.clone()];
    let mut fins = vec![0usize];
    for (k, v) in ops {
        match v {
            Some(v) => {
                log.put(k, v).unwrap();
                est.insert(k.clone(), v.clone());
            }
            None => {
                log.delete(k).unwrap();
                est.remove(k);
            }
        }
        estados.push(est.clone());
        fins.push(log.dev().hist.len());
    }
    let hist = log.into_dev().hist;
    (base, hist, estados, fins)
}

fn estado_do_log(log: &mut Log<Mem>) -> Estado {
    let chaves: Vec<Vec<u8>> = log.chaves().map(|k| k.to_vec()).collect();
    chaves.into_iter().map(|k| { let v = log.get(&k).unwrap().unwrap(); (k, v) }).collect()
}

/// Queda de energia em CADA setor (e em vários pontos dentro do setor que estava sendo gravado):
/// o log recuperado deve ser exatamente o estado depois de k operações, com k entre as que já
/// terminaram e a que estava em andamento. Nunca um estado "misturado".
#[test]
fn queda_de_energia_em_cada_setor_e_byte() {
    // Operações suficientes para compactar algumas vezes (HALF pequeno).
    let mut ops = Vec::new();
    for i in 0..60u32 {
        let k = format!("k{}", i % 5).into_bytes();
        if i % 9 == 8 {
            ops.push((k, None));
        } else {
            ops.push((k, Some(dados(i as u8, 200 + (i as usize * 131) % 1800))));
        }
    }
    let (base, hist, estados, fins) = roda(&ops);
    assert!(hist.len() > 100, "{}", hist.len());
    let mut cortes = 0;
    for n in 0..=hist.len() {
        // Variantes do último setor: nada, parcial em vários bytes, completo.
        let mut variantes: Vec<Option<usize>> = vec![None];
        if n > 0 {
            variantes.extend([Some(0), Some(1), Some(4), Some(8), Some(100), Some(255), Some(511)]);
        }
        for var in variantes {
            let mut d = base.clone();
            let completos = if var.is_some() { n - 1 } else { n };
            // k = quantas operações terminaram por completo antes do corte.
            let k = fins.iter().rposition(|&f| f <= completos).unwrap();
            for (lba, s) in &hist[..completos] {
                d.setores.insert(*lba, *s);
            }
            if let Some(bytes) = var {
                // Setor n-1 gravado só até `bytes` (o resto continua com o conteúdo antigo).
                let (lba, s) = &hist[n - 1];
                let mut atual = d.setores.get(lba).copied().unwrap_or([0; SETOR]);
                atual[..bytes].copy_from_slice(&s[..bytes]);
                d.setores.insert(*lba, atual);
            }
            let mut log = Log::open(d, 100, HALF).unwrap_or_else(|e| panic!("não abriu no corte {n}/{var:?}: {e:?}"));
            let obtido = estado_do_log(&mut log);
            let ok = obtido == estados[k] || (k + 1 < estados.len() && obtido == estados[k + 1]);
            assert!(ok, "corte {n} var {var:?}: estado inválido (k={k})");
            // E o log recuperado continua gravável.
            log.put(b"pos-queda", b"ok").unwrap();
            assert_eq!(log.get(b"pos-queda").unwrap().unwrap(), b"ok");
            cortes += 1;
        }
    }
    assert!(cortes > 800, "{cortes}");
}

/// Sequências de queda repetidas: recupera, escreve mais, cai de novo, várias vezes.
#[test]
fn quedas_em_sequencia() {
    let mut d = Mem::novo(1000);
    Log::format(&mut d, 100, HALF).unwrap();
    let mut modelo: Estado = BTreeMap::new();
    let mut rng = 12345u32;
    let mut prox = || { rng = rng.wrapping_mul(1664525).wrapping_add(1013904223); rng >> 8 };
    for rodada in 0..120 {
        let mut log = Log::open(d.clone(), 100, HALF).unwrap();
        assert_eq!(estado_do_log(&mut log), modelo, "rodada {rodada}");
        let nops = 1 + prox() % 6;
        log.dev().gravando_hist = true;
        let antes = log.dev().clone();
        let mut ops = Vec::new();
        for _ in 0..nops {
            let k = format!("k{}", prox() % 4).into_bytes();
            let v = dados(prox() as u8, (prox() % 2500) as usize);
            log.put(&k, &v).unwrap();
            ops.push((k, v));
        }
        let hist = log.into_dev().hist;
        // Corta num ponto aleatório (às vezes no fim: tudo gravado).
        let corte = (prox() as usize) % (hist.len() + 1);
        let mut novo = Mem { hist: vec![], gravando_hist: false, ..antes };
        for (lba, s) in &hist[..corte] {
            novo.setores.insert(*lba, *s);
        }
        // Aplica ao modelo as operações cujo registro ficou completo: descobre reabrindo.
        let mut r = Log::open(novo.clone(), 100, HALF).unwrap();
        let obtido = estado_do_log(&mut r);
        let mut m = modelo.clone();
        let mut achou = obtido == m;
        for (k, v) in &ops {
            m.insert(k.clone(), v.clone());
            if obtido == m {
                achou = true;
                break;
            }
        }
        assert!(achou, "rodada {rodada}: estado fora dos prefixos possíveis");
        modelo = obtido;
        d = novo;
    }
}

/// Compactação interrompida: a metade antiga vale até o cabeçalho novo estar gravado.
#[test]
fn queda_durante_a_compactacao() {
    let mut log = log_novo();
    for i in 0..4 {
        log.put(format!("k{i}").as_bytes(), &dados(i, 1500)).unwrap();
    }
    log.put(b"k0", &dados(99, 1500)).unwrap();
    let estado = estado_do_log(&mut log);
    let mut dev = log.into_dev();
    let antes = dev.clone();
    dev.hist.clear();
    dev.gravando_hist = true;
    let mut log = Log::open(dev, 100, HALF).unwrap();
    log.compacta().unwrap();
    let hist = log.into_dev().hist;
    assert!(hist.len() > 5);
    for n in 0..=hist.len() {
        let mut d = Mem { hist: vec![], gravando_hist: false, ..antes.clone() };
        for (lba, s) in &hist[..n] {
            d.setores.insert(*lba, *s);
        }
        let mut r = Log::open(d, 100, HALF).unwrap_or_else(|e| panic!("corte {n}: {e:?}"));
        assert_eq!(estado_do_log(&mut r), estado, "corte {n}");
    }
}

/// Cabeçalho novo gravado mas registros da cópia ainda não (SD reordena escritas): cai na metade antiga.
#[test]
fn compactacao_com_reordenacao_cai_na_metade_antiga() {
    let mut log = log_novo();
    for i in 0..4 {
        log.put(format!("k{i}").as_bytes(), &dados(i, 1500)).unwrap();
    }
    let estado = estado_do_log(&mut log);
    let antes = log.dev().clone();
    log.compacta().unwrap();
    let depois = log.into_dev();
    // Pega o cabeçalho novo (primeiro setor da metade B) mas nenhum registro novo.
    let mut d = antes.clone();
    let cab = depois.setores[&(100 + HALF)];
    d.setores.insert(100 + HALF, cab);
    let mut r = Log::open(d, 100, HALF).unwrap();
    assert_eq!(r.info.metade, 0, "deve ficar na metade antiga");
    assert_eq!(estado_do_log(&mut r), estado);
}

#[test]
fn registro_antigo_de_outra_epoca_nao_ressuscita() {
    // Depois de compactar, restos da metade reutilizada (época antiga) não podem aparecer.
    let mut log = log_novo();
    for i in 0..40u32 {
        log.put(format!("k{}", i % 3).as_bytes(), &dados(i as u8, 1000)).unwrap();
    }
    let est = estado_do_log(&mut log);
    let dev = log.into_dev();
    let mut r = Log::open(dev, 100, HALF).unwrap();
    assert_eq!(estado_do_log(&mut r), est);
    assert!(r.info.epoca >= 3);
}

#[test]
fn mbr_acha_a_particao_0xda() {
    let mut m = [0u8; 512];
    assert_eq!(leanos_store::region::acha_particao(&m), None, "sem assinatura");
    m[510] = 0x55;
    m[511] = 0xAA;
    assert_eq!(leanos_store::region::acha_particao(&m), None, "sem entrada 0xDA");
    // Entrada 1: FAT32; entrada 2: 0xDA, início 4 194 304, 16 777 216 setores (8 GiB).
    m[446 + 4] = 0x0C;
    m[446 + 16 + 4] = 0x0C;
    let e = 446 + 32;
    m[e + 4] = 0xDA;
    m[e + 8..e + 12].copy_from_slice(&4_194_304u32.to_le_bytes());
    m[e + 12..e + 16].copy_from_slice(&16_777_216u32.to_le_bytes());
    assert_eq!(leanos_store::region::acha_particao(&m), Some((4_194_304, 16_777_216)));
}

#[test]
fn le_pacote_em_buffer_proprio() {
    let mut dev = Mem::novo(5000);
    let l = Layout::format(&mut dev, 0, 5000, 600, 64).unwrap();
    let mut b = Builder::new();
    b.add("x", 0, dados(3, 12_345)).unwrap();
    let bytes = b.build();
    l.grava_pacote(&mut dev, &bytes).unwrap();
    let n = l.tamanho_pacote(&mut dev).unwrap() as usize;
    assert_eq!(n, bytes.len());
    let mut dest = vec![0xEEu8; n];
    l.le_pacote(&mut dev, &mut dest).unwrap();
    assert_eq!(dest, bytes);
}
