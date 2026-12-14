//! Testes do `rigpkg` (PC): cargo test --release --target x86_64-pc-windows-msvc
use rigpkg::*;

const EXEMPLO: &str = r#"
# pacote de exemplo (docs/RIG.md)
lops-rig 1
name "Show de sexta"
sample_rate 48000
input 1

module com.leanos.nam  plugins/nam.plg
module com.leanos.ir   plugins/ir.plg

board "Limpo Marshall"
  in_gain  -3
  gate     -60 6 1 50 100 -80   # abre histerese ataque hold soltura piso
  plugin com.leanos.nam  model=models/mesa.nbn  size=1.0
  eq     hp   80   0    0.707
  eq     peak 800  3    1.0
  plugin com.leanos.ir   ir=ir/cab.nbi   mode=0  level=0
  plugin com.leanos.ir   ir=ir/sala.nbi  mode=1  level=-12
  volume -3
end

board "Solo"
  plugin com.leanos.nam  model=models/jcm800.nbn
  plugin com.leanos.ir   ir=ir/cab.nbi
end
"#;

fn pkg() -> Package {
    parse(EXEMPLO).strict().expect("o exemplo do docs/RIG.md tem de ler sem erro")
}

#[test]
fn parses_the_example_from_the_doc() {
    let p = pkg();
    assert_eq!((p.name.as_str(), p.sample_rate, p.input), ("Show de sexta", 48000, 1));
    assert_eq!(p.modules.len(), 2);
    assert_eq!(p.modules[0], Module { id: "com.leanos.nam".into(), path: "plugins/nam.plg".into() });
    assert_eq!(p.boards.len(), 2);
    let b = &p.boards[0];
    assert_eq!(b.name, "Limpo Marshall");
    assert_eq!((b.in_gain, b.volume), (-3.0, -3.0));
    assert_eq!(b.gate, Some(Gate { open_db: -60.0, hyst_db: 6.0, attack_ms: 1.0, hold_ms: 50.0, release_ms: 100.0, floor_db: -80.0 }));
    assert_eq!(b.stages.len(), 5);
    let Stage::Plugin(nam) = &b.stages[0] else { panic!() };
    assert_eq!((nam.id.as_str(), nam.get("model"), nam.get("size")), ("com.leanos.nam", Some("models/mesa.nbn"), Some("1.0")));
    assert!(matches!(b.stages[1], Stage::Eq(EqBand { kind: EqKind::HighPass, freq, .. }) if freq == 80.0));
    let Stage::Plugin(room) = &b.stages[4] else { panic!() };
    assert_eq!((room.get("mode"), room.get("level")), (Some("1"), Some("-12")));
    assert_eq!(room.line, 18);
    // a ordem dos estagios e a do arquivo; o segundo board usa os padroes
    assert_eq!((p.boards[1].in_gain, p.boards[1].volume, p.boards[1].gate), (0.0, 0.0, None));
}

#[test]
fn example_has_no_errors_and_writing_then_reading_gives_the_same_package() {
    let p = pkg();
    let issues = check(&p);
    assert!(!has_errors(&issues), "{issues:?}");
    let again = parse(&p.to_text()).strict().expect("o que o escritor gera tem de ler");
    // as linhas mudam (o texto e reescrito); o resto tem de ser igual
    let strip = |mut p: Package| {
        for b in &mut p.boards {
            b.line = 0;
            for s in &mut b.stages {
                if let Stage::Plugin(ps) = s {
                    ps.line = 0;
                }
            }
        }
        p
    };
    assert_eq!(strip(p.clone()), strip(again));
    // escrever duas vezes da o mesmo texto (deterministico)
    assert_eq!(p.to_text(), parse(&p.to_text()).strict().unwrap().to_text());
}

#[test]
fn names_with_spaces_and_quotes_survive_a_round_trip() {
    let mut p = Package { name: "Show \"da\" noite #1".into(), ..Default::default() };
    let mut b = Board::new("Meu board # 2");
    b.stages.push(Stage::Plugin(PluginStage::new("com.leanos.nam").with("model", "models/a b.nbn")));
    p.boards.push(b);
    let back = parse(&p.to_text()).strict().unwrap();
    assert_eq!(back.name, "Show 'da' noite #1".replace("'", "'"), "aspas internas viram apostrofo");
    assert_eq!(back.boards[0].name, "Meu board # 2");
    assert_eq!(back.boards[0].stages.len(), 1);
}

#[test]
fn header_errors_invalidate_the_package() {
    let r = parse("board \"x\"\nend\n");
    assert!(r.package.is_none());
    assert_eq!((r.errors[0].line, r.errors[0].msg.contains("lops-rig 1")), (1, true));
    let r = parse("lops-rig 2\n");
    assert!(r.package.is_none());
    assert!(r.errors[0].msg.contains("nao suportada"));
    let r = parse("");
    assert!(r.package.is_none());
}

#[test]
fn a_bad_board_is_dropped_but_the_others_are_kept() {
    let t = "lops-rig 1\nboard \"bom\"\n  plugin com.leanos.nam model=models/a.nbn\nend\nboard \"ruim\"\n  eq hp abc 0 1\n  plugin com.leanos.nam model=models/b.nbn\nend\nboard \"outro\"\n  volume -1\nend\n";
    let r = parse(t);
    let p = r.package.expect("o pacote existe");
    assert_eq!(p.boards.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["bom", "outro"]);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].line, 6);
    assert!(r.errors[0].msg.contains("nao e um numero"), "{}", r.errors[0].msg);
}

#[test]
fn syntax_errors_carry_line_numbers() {
    let cases: &[(&str, usize, &str)] = &[
        ("lops-rig 1\nfoo bar\n", 2, "instrucao desconhecida"),
        ("lops-rig 1\nboard \"a\"\nboard \"b\"\nend\n", 3, "dentro de board"),
        ("lops-rig 1\nboard \"a\"\n  plugin com.leanos.nam model\nend\n", 3, "sem \"=\""),
        ("lops-rig 1\nboard \"a\"\n  plugin com.leanos.nam model=a.nbn model=b.nbn\nend\n", 3, "repetida"),
        ("lops-rig 1\nboard \"a\"\n  gate 1 2 3\nend\n", 3, "espera 6"),
        ("lops-rig 1\nboard \"a\"\n  eq banda 1 2 3\nend\n", 3, "tipo de eq"),
        ("lops-rig 1\nboard \"a\"\n", 2, "sem o \"end\""),
        ("lops-rig 1\nend\n", 2, "sem board"),
        ("lops-rig 1\nname \"sem fechar\n", 2, "aspas"),
        ("lops-rig 1\nvolume 3\n", 2, "so vale dentro de um board"),
        ("lops-rig 1\nboard \"a\"\n  name \"x\"\nend\n", 3, "nao vale dentro de um board"),
    ];
    for (text, line, frag) in cases {
        let r = parse(text);
        assert!(r.errors.iter().any(|e| e.line == *line && e.msg.contains(frag)), "{text:?}: {:?}", r.errors);
    }
}

fn board_with(stages: Vec<Stage>) -> Package {
    let mut b = Board::new("t");
    b.stages = stages;
    Package { name: "p".into(), boards: vec![b], ..Default::default() }
}

fn nam(model: &str) -> Stage {
    Stage::Plugin(PluginStage::new("com.leanos.nam").with("model", model))
}

fn msgs(p: &Package) -> Vec<String> {
    check(p).into_iter().filter(|i| i.severity == Severity::Error).map(|i| i.msg).collect()
}

#[test]
fn check_enforces_the_leanos_mode_rules() {
    // formatos que nao rodam aqui
    let vst = board_with(vec![Stage::Plugin(PluginStage::new("vst3:ABCDEF").with("preset", "x"))]);
    assert!(msgs(&vst).iter().any(|m| m.contains("desconhecido no modo LeanOS")));
    // asset ausente, extensao errada, caminho perigoso, maiuscula
    assert!(msgs(&board_with(vec![Stage::Plugin(PluginStage::new("com.leanos.nam"))])).iter().any(|m| m.contains("falta model=")));
    assert!(msgs(&board_with(vec![nam("models/a.nam")])).iter().any(|m| m.contains("invalido")));
    assert!(msgs(&board_with(vec![nam("../x.nbn")])).iter().any(|m| m.contains("invalido")));
    assert!(msgs(&board_with(vec![nam("/abs/x.nbn")])).iter().any(|m| m.contains("invalido")));
    assert!(msgs(&board_with(vec![nam("models/A.nbn")])).iter().any(|m| m.contains("invalido")));
    assert!(msgs(&board_with(vec![nam("models\\a.nbn")])).iter().any(|m| m.contains("invalido")));
    // parametro fora da faixa, nao numerico, chave desconhecida, modo invalido
    let mut s = PluginStage::new("com.leanos.nam").with("model", "m/a.nbn").with("size", "2");
    assert!(msgs(&board_with(vec![Stage::Plugin(s.clone())])).iter().any(|m| m.contains("fora de")));
    s.args[1].1 = "abc".into();
    assert!(msgs(&board_with(vec![Stage::Plugin(s)])).iter().any(|m| m.contains("nao e um numero")));
    let s = PluginStage::new("com.leanos.nam").with("model", "m/a.nbn").with("xyz", "1");
    assert!(msgs(&board_with(vec![Stage::Plugin(s)])).iter().any(|m| m.contains("chave desconhecida")));
    let s = PluginStage::new("com.leanos.ir").with("ir", "ir/a.nbi").with("mode", "2");
    assert!(msgs(&board_with(vec![Stage::Plugin(s)])).iter().any(|m| m.contains("fora de") || m.contains("mode deve ser")));
    // taxa, entrada, boards, estagios, nomes
    let mut p = board_with(vec![nam("m/a.nbn")]);
    p.sample_rate = 44100;
    p.input = 9;
    assert!(msgs(&p).iter().any(|m| m.contains("48000")));
    assert!(msgs(&p).iter().any(|m| m.contains("canal de entrada")));
    let empty = Package::default();
    assert!(msgs(&empty).iter().any(|m| m.contains("nenhum board")));
    assert!(msgs(&board_with(vec![])).iter().any(|m| m.contains("nenhum estagio")));
    let many = board_with((0..=MAX_STAGES).map(|_| Stage::Eq(EqBand { kind: EqKind::Peak, freq: 1000.0, gain_db: 0.0, q: 1.0 })).collect());
    assert!(msgs(&many).iter().any(|m| m.contains("estagios (maximo")));
    let mut p = board_with(vec![nam("m/a.nbn")]);
    p.boards[0].name = "x".repeat(MAX_NAME + 1);
    assert!(msgs(&p).iter().any(|m| m.contains("nome do board")));
    // modulo desconhecido ou com caminho invalido
    let mut p = board_with(vec![nam("m/a.nbn")]);
    p.modules.push(Module { id: "com.x.y".into(), path: "plugins/y.plg".into() });
    p.modules.push(Module { id: "com.leanos.nam".into(), path: "plugins/nam.so".into() });
    let m = msgs(&p);
    assert!(m.iter().any(|m| m.contains("plugin desconhecido")) && m.iter().any(|m| m.contains("caminho")));
}

#[test]
fn cpu_estimate_flags_chains_that_do_not_fit() {
    // 1 NAM + cab + sala + gate + 2 eq + ganhos ~ 92 us (medido no Pi: 91,9): cabe com folga
    let ok = &pkg().boards[0];
    let c = board_cost_us(ok);
    assert!((88.0..100.0).contains(&c), "{c}");
    // NAM Lite custa bem menos que o Full (Pi: board Lite 36 us contra 80 us)
    let lite = board_with(vec![Stage::Plugin(PluginStage::new("com.leanos.nam").with("model", "m/a.nbn").with("size", "0"))]);
    assert!(board_cost_us(&lite.boards[0]) < 30.0);
    // 10 NAM em serie estouram a metade do orcamento (666 us)
    let p = board_with((0..10).map(|_| nam("m/a.nbn")).collect());
    assert!(msgs(&p).iter().any(|m| m.contains("custo estimado")), "{:?}", msgs(&p));
    // 7 NAM ficam perto do limite: aviso, nao erro
    let p = board_with((0..7).map(|_| nam("m/a.nbn")).collect());
    let issues = check(&p);
    assert!(!has_errors(&issues));
    assert!(issues.iter().any(|i| i.severity == Severity::Warning));
}

#[test]
fn path_ok_rules() {
    for ok in ["a.nbn", "models/mesa.nbn", "ir/sala-2s.nbi", "plugins/nam.plg"] {
        assert!(path_ok(ok), "{ok}");
    }
    for bad in ["", "/a", "a/", "a//b", "./a", "a/../b", "..", "a\\b", "c:/a", "Models/a.nbn", "a b\n.nbn"] {
        assert!(!path_ok(bad), "{bad:?}");
    }
}

/// A tabela `KNOWN` tem de bater com os descritores LOPS reais dos plugins.
#[test]
fn known_table_matches_the_real_plugin_descriptors() {
    use lops::host::Module as LModule;
    let nam = unsafe { LModule::from_table(&lops::table::<plg_nam::NamPlugin>()) }.unwrap();
    let ir = unsafe { LModule::from_table(&lops::table::<plg_ir::IrPlugin>()) }.unwrap();
    let gate = unsafe { LModule::from_table(&lops::table::<plg_gate::GatePlugin>()) }.unwrap();
    let eq = unsafe { LModule::from_table(&lops::table::<plg_eq::EqPlugin>()) }.unwrap();
    let octave = unsafe { LModule::from_table(&lops::table::<plg_octave::OctavePlugin>()) }.unwrap();
    let delay = unsafe { LModule::from_table(&lops::table::<plg_delay::DelayPlugin>()) }.unwrap();
    let tuner = unsafe { LModule::from_table(&lops::table::<plg_tuner::TunerPlugin>()) }.unwrap();
    let resamp = unsafe { LModule::from_table(&lops::table::<plg_resamp::ResampPlugin>()) }.unwrap();
    let metronome = unsafe { LModule::from_table(&lops::table::<plg_metronome::MetronomePlugin>()) }.unwrap();
    let meter = unsafe { LModule::from_table(&lops::table::<plg_meter::MeterPlugin>()) }.unwrap();
    let mute = unsafe { LModule::from_table(&lops::table::<plg_mute::MutePlugin>()) }.unwrap();
    let gain = unsafe { LModule::from_table(&lops::table::<plg_gain::GainPlugin>()) }.unwrap();
    for m in [&nam, &ir, &gate, &eq, &octave, &delay, &mute, &meter, &metronome, &tuner, &resamp, &gain] {
        let k = known(&m.desc.id).unwrap_or_else(|| panic!("{} falta em KNOWN", m.desc.id));
        assert_eq!(k.assets.len(), m.desc.assets.len(), "{}", k.id);
        for (a, (name, ext)) in m.desc.assets.iter().zip(k.assets) {
            assert_eq!((a.name.as_str(), a.ext.as_str()), (*name, *ext), "{}", k.id);
        }
        assert_eq!(k.params.len(), m.desc.params.len(), "{}", k.id);
        for (p, (name, lo, hi, def)) in m.desc.params.iter().zip(k.params) {
            assert_eq!((p.name.as_str(), p.min, p.max, p.default), (*name, *lo, *hi, *def), "{}", k.id);
        }
    }
    assert_eq!(KNOWN.len(), 12, "plugin novo: acrescente o teste de descritor aqui");
}

#[test]
fn block_instruction_round_trips_and_is_checked() {
    let t = "lops-rig 1\nname x\nblock 32\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\nend\n";
    let p = parse(t).strict().unwrap();
    assert_eq!(p.block, 32);
    assert!(!has_errors(&check(&p)));
    assert!(p.to_text().contains("block 32\n"));
    assert_eq!(parse(&p.to_text()).strict().unwrap().block, 32);
    // padrao 64: nao e escrito
    let q = parse("lops-rig 1\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\nend\n").strict().unwrap();
    assert_eq!(q.block, 64);
    assert!(!q.to_text().contains("block"));
    // valores invalidos
    for bad in ["8", "20", "256", "abc"] {
        let t = format!("lops-rig 1\nblock {bad}\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\nend\n");
        let r = parse(&t);
        let rejected = match r.package {
            Some(p) => msgs(&p).iter().any(|m| m.contains("block")),
            None => true,
        } || !r.errors.is_empty();
        assert!(rejected, "block {bad}");
    }
    // blocos menores custam menos por amostra (medido no Pi com bloco 32)
    let b = &pkg().boards[0];
    assert!(board_cost_us_at(b, 32) < board_cost_us_at(b, 64) && board_cost_us_at(b, 16) <= board_cost_us_at(b, 64));
}

const MIDI_PKG: &str = "lops-rig 1
name x
midi cc 20 next
midi cc 21 prev
midi note 36 mute
midi note 37 board 2
midi pc board
midi cc 7 volume -60 6
midi cc 8 in_gain -12 12
board \"a\"
  plugin com.leanos.nam model=m/a.nbn
end
board \"b\"
  plugin com.leanos.nam model=m/b.nbn
end
";

#[test]
fn midi_map_parses_writes_and_checks() {
    let p = parse(MIDI_PKG).strict().expect("o mapa MIDI de exemplo le sem erro");
    assert_eq!(p.midi.len(), 7);
    assert_eq!(p.midi[0], MidiMap { trigger: MidiTrigger::Cc(20), action: MidiAction::Next, line: 3 });
    assert_eq!(p.midi[3].action, MidiAction::Board(2));
    assert_eq!(p.midi[4].trigger, MidiTrigger::Program);
    assert_eq!(p.midi[5].action, MidiAction::Volume { min_db: -60.0, max_db: 6.0 });
    assert!(!has_errors(&check(&p)), "{:?}", check(&p));
    // ida e volta
    let back = parse(&p.to_text()).strict().unwrap();
    let strip = |m: &[MidiMap]| m.iter().map(|x| (x.trigger, x.action.clone())).collect::<Vec<_>>();
    assert_eq!(strip(&p.midi), strip(&back.midi));
}

#[test]
fn midi_errors_are_reported_with_lines() {
    let cases: &[(&str, &str)] = &[
        ("midi", "espera cc, note ou pc"),
        ("midi cc 200 next", "fora de 0 a 127"),
        ("midi cc 1", "falta a acao"),
        ("midi cc 1 volta", "acao"),
        ("midi cc 1 board", "invalida"),
        ("midi pc next", "midi pc espera"),
        ("midi sysex 1 next", "desconhecido"),
        ("midi cc 1 volume -60", "invalida"),
    ];
    for (line, frag) in cases {
        let t = format!("lops-rig 1\n{line}\n");
        let r = parse(&t);
        assert!(r.errors.iter().any(|e| e.line == 2 && e.msg.contains(frag)), "{line:?}: {:?}", r.errors);
    }
    // regras do verificador
    let mk = |extra: &str| parse(&format!("lops-rig 1\n{extra}\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\nend\n")).strict().unwrap();
    assert!(msgs(&mk("midi cc 1 board 5")).iter().any(|m| m.contains("nao existe")));
    assert!(msgs(&mk("midi cc 1 next\nmidi cc 1 prev")).iter().any(|m| m.contains("duas vezes")));
    assert!(msgs(&mk("midi note 1 volume -10 0")).iter().any(|m| m.contains("so valem com CC")));
    assert!(msgs(&mk("midi cc 1 volume 6 -60")).iter().any(|m| m.contains("faixa")));
    assert!(msgs(&mk("midi cc 1 volume -70 0")).iter().any(|m| m.contains("faixa")));
    assert!(!has_errors(&check(&mk("midi cc 1 mute\nmidi note 1 mute"))));
}

#[test]
fn midi_param_maps_a_plugin_parameter() {
    let t = "lops-rig 1\nmidi cc 9 param com.leanos.nam size 0 1\nmidi cc 10 param com.leanos.ir:2 level -30 0\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\n  plugin com.leanos.ir ir=i/c.nbi\n  plugin com.leanos.ir ir=i/r.nbi mode=1\nend\n";
    let p = parse(t).strict().unwrap();
    assert_eq!(p.midi[0].action, MidiAction::Param { plugin: "com.leanos.nam".into(), nth: 1, name: "size".into(), min: 0.0, max: 1.0 });
    assert_eq!(p.midi[1].action, MidiAction::Param { plugin: "com.leanos.ir".into(), nth: 2, name: "level".into(), min: -30.0, max: 0.0 });
    assert!(!has_errors(&check(&p)), "{:?}", check(&p));
    let back = parse(&p.to_text()).strict().unwrap();
    assert_eq!(back.midi.iter().map(|m| m.action.clone()).collect::<Vec<_>>(), p.midi.iter().map(|m| m.action.clone()).collect::<Vec<_>>());
    // erros
    let mk = |extra: &str| parse(&format!("lops-rig 1\n{extra}\nboard \"a\"\n  plugin com.leanos.nam model=m/a.nbn\nend\n")).strict().unwrap();
    assert!(msgs(&mk("midi cc 1 param com.leanos.nam xyz 0 1")).iter().any(|m| m.contains("nao tem o parametro")));
    assert!(msgs(&mk("midi cc 1 param com.x.y size 0 1")).iter().any(|m| m.contains("desconhecido")));
    assert!(msgs(&mk("midi cc 1 param com.leanos.nam size 0 2")).iter().any(|m| m.contains("fora do intervalo")));
    assert!(msgs(&mk("midi note 1 param com.leanos.nam size 0 1")).iter().any(|m| m.contains("so valem com CC")));
    let w = check(&mk("midi cc 1 param com.leanos.ir level -30 0"));
    assert!(w.iter().any(|i| i.severity == Severity::Warning && i.msg.contains("nenhum board")), "{w:?}");
    assert!(parse("lops-rig 1\nmidi cc 1 param com.leanos.nam:0 size 0 1\n").errors.iter().any(|e| e.msg.contains("instancia")));
    assert!(!parse("lops-rig 1\nmidi cc 1 param com.leanos.nam size 0\n").errors.is_empty());
}

/// Modulo alternativo do cartao por caminho absoluto: so /plugins/<nome>.plg.
#[test]
fn module_path_accepts_only_plugins_dir_absolute() {
    let mk = |path: &str| format!("lops-rig 1
module com.leanos.octave {path}
board \"a\"
  plugin com.leanos.octave
end
");
    for ok in ["/plugins/octavesp.plg", "plugins/octave.plg"] {
        let p = parse(&mk(ok)).strict().unwrap();
        assert!(!has_errors(&check(&p)), "{ok}: {:?}", check(&p));
    }
    for bad in ["/dados/x.plg", "/plugins/a/b.plg", "/plugins/../x.plg", "/Plugins/x.plg", "/plugins/X.plg"] {
        let p = parse(&mk(bad)).strict().unwrap();
        assert!(has_errors(&check(&p)), "{bad} devia ser recusado");
    }
}

#[test]
fn taxa_dsp_multitaxa() {
    // docs/MULTITAXA.md §10: sem a instrucao = Legado; `fluxo`; `48000` (q2 padrao) e q0/q1; erro fora disso; to_text ida e volta
    let base = "lops-rig 1\nname \"m\"\nsample_rate 48000\n";
    let fim = "board \"b\"\nend\n";
    let le = |meio: &str| rigpkg::parse(&format!("{base}{meio}{fim}"));
    assert_eq!(le("").package.unwrap().taxa_dsp, rigpkg::TaxaDsp::Legado);
    assert_eq!(le("taxa_dsp fluxo\n").package.unwrap().taxa_dsp, rigpkg::TaxaDsp::Fluxo);
    assert_eq!(le("taxa_dsp 48000\n").package.unwrap().taxa_dsp, rigpkg::TaxaDsp::Baixa { qualidade: 2 });
    assert_eq!(le("taxa_dsp 48000 q0\n").package.unwrap().taxa_dsp, rigpkg::TaxaDsp::Baixa { qualidade: 0 });
    assert!(!le("taxa_dsp 44100\n").errors.is_empty());
    assert!(!le("taxa_dsp 48000 q9\n").errors.is_empty());
    for t in ["taxa_dsp fluxo\n", "taxa_dsp 48000 q1\n"] {
        let p = le(t).package.unwrap();
        let q = rigpkg::parse(&p.to_text()).package.unwrap();
        assert_eq!((q.taxa_dsp, q.to_text()), (p.taxa_dsp, p.to_text()));
    }
}

#[test]
fn ramos_em_paralelo_leem_validam_e_voltam_ao_texto() {
    // linha de base (usuario 2026-12-08): `ramo` separa ramos em paralelo, somados; sem `ramo` o board e serie como sempre
    let txt = "lops-rig 1\nname \"par\"\nsample_rate 48000\nboard \"p2\"\n  plugin com.leanos.gain gain=0\n  plugin com.leanos.gate\nramo\n  plugin com.leanos.gain gain=0\n  plugin com.leanos.gate\nend\nboard \"s\"\n  plugin com.leanos.gain gain=0\nend\n";
    let p = parse(txt).strict().expect("le");
    assert_eq!(p.boards[0].ramos, vec![2]);
    assert!(p.boards[1].ramos.is_empty());
    let issues = check(&p);
    assert!(!has_errors(&issues), "{issues:?}");
    let again = parse(&p.to_text()).strict().expect("relê");
    assert_eq!(again.boards[0].ramos, vec![2]);
    assert_eq!(p.to_text(), again.to_text());
    // ramo no inicio do board e erro de leitura; ramo vazio (dois seguidos ou no fim) e erro de validacao
    assert!(parse("lops-rig 1\nname \"x\"\nsample_rate 48000\nboard \"a\"\nramo\n  plugin com.leanos.gate\nend\n").strict().is_err());
    let mut v = p.clone();
    v.boards[0].ramos = vec![2, 2];
    assert!(has_errors(&check(&v)));
    v.boards[0].ramos = vec![4];
    assert!(has_errors(&check(&v)));
}

#[test]
fn threads_le_valida_e_volta_ao_texto() {
    // fase 3 da linha de base (usuario 2026-12-09): `threads 2` = ramos em paralelo divididos entre 2 threads (fork-join)
    let base = "lops-rig 1\nname \"t\"\nsample_rate 48000\n";
    let p = parse(&format!("{base}threads 2\nboard \"a\"\n  plugin com.leanos.gate\nramo\n  plugin com.leanos.gate\nend\n")).strict().expect("le");
    assert_eq!(p.threads, 2);
    let again = parse(&p.to_text()).strict().expect("rele");
    assert_eq!(again.threads, 2);
    assert_eq!(p.to_text(), again.to_text());
    // sem a instrucao = 1 e o texto nao muda
    let q = parse(&format!("{base}board \"a\"\n  plugin com.leanos.gate\nend\n")).strict().expect("le");
    assert_eq!(q.threads, 1);
    assert!(!q.to_text().contains("threads"));
    // so 1 ou 2, e fora de board
    assert!(parse(&format!("{base}threads 3\nboard \"a\"\n  plugin com.leanos.gate\nend\n")).strict().is_err());
    assert!(parse(&format!("{base}board \"a\"\n  threads 2\n  plugin com.leanos.gate\nend\n")).strict().is_err());
}

/// Pacotes do plano de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md): leem sem erro; 1/2/4 cadeias NAM+IR (2 e 4 em `ramo` paralelo) e `threads 2`
/// so nas variantes `t`. A cadeia vazia (v0) e passa-direto.
#[test]
fn pacotes_do_plano_de_bloqueios() {
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../sdcard/files/testes/bloqueio/pk");
    // (pacote, ramos (cadeias em paralelo), threads, estagios NAM+IR por board)
    for (nome, cadeias, threads, plugins) in [("v0", 1usize, 1u8, 0usize), ("n1", 1, 1, 2), ("n2", 2, 1, 4), ("n2t", 2, 2, 4), ("n4", 4, 1, 8), ("n4t", 4, 2, 8)] {
        let texto = std::fs::read_to_string(format!("{base}/{nome}/rig.txt")).unwrap();
        let parsed = parse(&texto);
        assert!(parsed.errors.is_empty(), "{nome}: {:?}", parsed.errors);
        let pkg = parsed.package.expect(nome);
        assert_eq!(pkg.boards.len(), 1, "{nome}: um board");
        assert_eq!(pkg.threads as u8, threads, "{nome}: threads");
        let b = &pkg.boards[0];
        assert_eq!(b.ramos.len() + 1, cadeias, "{nome}: cadeias (ramos + o primeiro)");
        assert_eq!(b.stages.iter().filter(|s| matches!(s, Stage::Plugin { .. })).count(), plugins, "{nome}: plugins");
        // so erros de pacote contam aqui: modelos/IR vem do cartao e nao existem no PC
        let erros: Vec<_> = check(&pkg).into_iter().filter(|i| i.severity == Severity::Error && !i.msg.contains("model") && !i.msg.contains("ir/") && !i.msg.contains("nbn") && !i.msg.contains("nbi")).collect();
        assert!(erros.is_empty(), "{nome}: {erros:?}");
    }
}
