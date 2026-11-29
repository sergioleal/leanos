//! Importador do VSTBoard e formatos de board/setlist.

use leanos_store::pkg::{Package, build::Builder};
use leanos_store::show::{Board, Ponta, Setlist, Tipo};
use leanos_store::vstboard::{self, Opcoes};
use std::fs;

const BOARD: &str = r#"
name = "9 Teste"
in_db = -1.5

[[nodes]]
id = 1
preset = "4 Lead/1 Base"
state = "VlNUQgEAAAA="
pos = [150, 20]
midi = true
in_db = 0.0
out_db = 2.5

[nodes.plugin]
path = 'C:\Program Files\Common Files\VST3\Amp.vst3'
class_id = "01EFCDAB8291EBFA4E4453504E4A5058"
name = "Amp"

[[nodes]]
id = 2
builtin = "mixer"
ports = 3
port_db = [0.0, -6.0]
port_mute = [false, false, true]

[[nodes]]
id = 3
builtin = "delay"
[nodes.delay]
zone = 2
detune_cents = 4.0

[[nodes]]
id = 4
builtin = "octave"
[nodes.octave]
up = true
octaves = 1
interval = 3
cents = -12.5

[[nodes]]
id = 5
builtin = "gm"
[nodes.gm]
soundfont = "gm.sf2"
bank = 128
program = 9
gain_db = -3.0

[[nodes]]
id = 6
builtin = "mute"
mute = true

[[edges]]
from = "in"
to = "n1"

[[edges]]
from = "mid2"
to = "n5"

[[edges]]
from = "n2"
to = "out"
to_port = 0

[[edges]]
from = "n1"
to = "n2"
to_port = 2
"#;

fn pasta_teste() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("leanos-store-vst-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("boards")).unwrap();
    fs::create_dir_all(d.join("soundfonts")).unwrap();
    fs::create_dir_all(d.join("media")).unwrap();
    fs::write(d.join("boards/9 Teste.board.toml"), BOARD).unwrap();
    fs::write(d.join("soundfonts/gm.sf2"), b"SF2DATA").unwrap();
    fs::write(d.join("media/a.mid"), b"MThd").unwrap();
    fs::write(d.join("media/a.wav"), b"RIFF").unwrap();
    fs::write(
        d.join("config.toml"),
        r#"
[setlist]
auto_advance = false
delay_s = 3.0
repeat = true

[[setlist.items]]
name = "Música 1"
board = "9 Teste"

[setlist.items.player]
file = "media/a.mid"
backing = "media/a.wav"
control_track = 4
looping = true
muted = [1, 2]
backing_gain = 0.5
backing_offset_ms = -20

[[setlist.items]]
name = "Sem arquivos"
[setlist.items.player]
file = "media/nao-existe.mid"
"#,
    )
    .unwrap();
    d
}

#[test]
fn importa_so_o_que_o_leanos_usa() {
    let d = pasta_teste();
    let mut b = Builder::new();
    let rel = vstboard::importa(&d, &Opcoes::default(), &mut b).unwrap();
    assert_eq!((rel.boards, rel.musicas, rel.midia, rel.soundfonts), (1, 2, 2, 1));
    assert_eq!(rel.avisos.len(), 1, "{:?}", rel.avisos);
    let bytes = b.build();
    let p = Package::parse(&bytes).unwrap();
    p.verify().unwrap();
    let nomes: Vec<&str> = p.iter().map(|e| e.nome).collect();
    assert_eq!(nomes, ["boards/9 Teste", "media/a.mid", "media/a.wav", "setlist", "soundfonts/gm.sf2"]);
    // Sem o state do VST3, o board é minúsculo.
    let raw = p.get("boards/9 Teste").unwrap().dados;
    assert!(raw.len() < 300, "{}", raw.len());

    let bd = Board::decode(raw).unwrap();
    assert_eq!((bd.nome.as_str(), bd.in_db, bd.nos.len(), bd.ligacoes.len()), ("9 Teste", -1.5, 6, 4));
    match &bd.nos[0].tipo {
        Tipo::Plugin { nome, class_id, preset } => {
            assert_eq!((nome.as_str(), preset.as_str()), ("Amp", "4 Lead/1 Base"));
            assert_eq!(class_id[..3], [0x01, 0xEF, 0xCD]);
        }
        t => panic!("{t:?}"),
    }
    assert_eq!(bd.nos[0].out_db, 2.5);
    assert_eq!(bd.nos[1].tipo, Tipo::Mixer { portas: vec![(0.0, false), (-6.0, false), (0.0, true)] });
    assert!(matches!(bd.nos[2].tipo, Tipo::Delay { zona: 2, detune_cents, .. } if detune_cents == 4.0));
    assert!(matches!(bd.nos[3].tipo, Tipo::Octave { acima: true, intervalo: 3, cents, .. } if cents == -12.5));
    assert_eq!(bd.nos[4].tipo, Tipo::Gm { soundfont: "soundfonts/gm.sf2".into(), banco: 128, programa: 9, ganho_db: -3.0 });
    assert!(bd.nos[5].mudo && matches!(bd.nos[5].tipo, Tipo::Mute));
    assert_eq!(bd.ligacoes[1].de, Ponta::MidiFaixa(2));
    assert_eq!((bd.ligacoes[3].de, bd.ligacoes[3].porta_para), (Ponta::No(1), 2));
    // Roundtrip exato.
    assert_eq!(Board::decode(&bd.encode()).unwrap(), bd);

    let sl = Setlist::decode(p.get("setlist").unwrap().dados).unwrap();
    assert!(!sl.avanca_sozinho && sl.repete && sl.atraso_s == 3.0);
    let m = &sl.itens[0];
    assert_eq!((m.nome.as_str(), m.board.as_str(), m.midi.as_str(), m.backing.as_str()), ("Música 1", "9 Teste", "media/a.mid", "media/a.wav"));
    assert_eq!((m.faixa_controle, m.repete, m.ganho_backing, m.offset_backing_ms), (4, true, 0.5, -20));
    assert_eq!(m.mudas, [1, 2]);
    assert_eq!(sl.itens[1].midi, "", "arquivo ausente vira vazio, com aviso");
    assert_eq!(sl.itens[1].faixa_controle, -1);
    assert_eq!(Setlist::decode(&sl.encode()).unwrap(), sl);
    let _ = fs::remove_dir_all(d);
}

#[test]
fn estado_so_com_a_opcao() {
    let d = pasta_teste();
    let mut b = Builder::new();
    vstboard::importa(&d, &Opcoes { guarda_estado: true, ..Default::default() }, &mut b).unwrap();
    let bytes = b.build();
    let p = Package::parse(&bytes).unwrap();
    assert_eq!(p.get("state/9 Teste/n1").unwrap().dados, b"VSTB\x01\0\0\0");
    let _ = fs::remove_dir_all(d);
}

#[test]
fn decodificadores_recusam_lixo() {
    assert!(Board::decode(b"").is_err());
    assert!(Board::decode(b"LBRD\x01\x00").is_err());
    assert!(Setlist::decode(b"XXXX").is_err());
    let d = Board { nome: "x".into(), ..Default::default() }.encode();
    for n in 0..d.len() {
        assert!(Board::decode(&d[..n]).is_err(), "truncado em {n}");
    }
    assert_eq!(vstboard::base64("VlNUQg=="), b"VSTB");
}
