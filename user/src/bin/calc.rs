//! calc: a calculadora do LeanOS, o primeiro (e único) aplicativo do sistema.
//!
//! - Números e operações pelo teclado do Pi: 0-9 . + - * / , Enter ou = (igual),
//!   Backspace (apaga), Esc (zera tudo).
//! - Voltar ao menu: tecla Menu do D6. A navegação entre aplicativos é toda pelo D6;
//!   só quando o D6 NÃO está ligado a tecla q serve de plano B.
//! - Atalhos: n = +/-, r = raiz, s = x2, i = 1/x, p = pi.
//! - O FIFINE D6 (se estiver ligado) vira o painel de funções: 15 teclas com
//!   memória (MC MR M+ M-), C, raiz, quadrado, 1/x, sinal, %, pi, Ans, apagar, CE e =.
//!   Os ícones das teclas estão em user/calc_assets/ (exportados uma vez).
//! - Os dígitos grandes são feitos de blocos (█); a tela é redesenhada por cima
//!   (cursor no topo, \x0b) sem apagar, para não piscar.
//! Funcionamento "de bolso": cada operador executa a anterior (12+3*4= dá 60).
//! Contas em f64 (ponto flutuante de software) mostradas com 10 dígitos
//! significativos, então 0,1 + 0,2 mostra 0,3.
#![no_std]
#![no_main]

use core::fmt::{self, Write};
use ulib::print;

ulib::entry!(main);

/// Ícones das 15 teclas do D6 (JPEG 100x100 girado 180 graus), em ordem visual.
const ICONS: [&[u8]; 15] = [
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k0.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k1.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k2.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k3.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k4.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k5.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k6.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k7.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k8.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k9.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k10.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k11.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k12.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k13.jpg")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/calc_assets/k14.jpg")),
];

const PI: f64 = 3.141592653589793;
/// Largura da tela de texto usada (cabe nos 80 caracteres do QEMU).
const W: usize = 78;
const MAX_DIGITS: usize = 10;
const TAPE: usize = 8;

// ---------------------------------------------------------------- texto

/// Texto de tamanho fixo (os programas não têm heap).
struct Text<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Text<N> {
    const fn new() -> Self {
        Self { b: [0; N], n: 0 }
    }
    fn clear(&mut self) {
        self.n = 0;
    }
    fn push_str(&mut self, s: &str) {
        for &c in s.as_bytes() {
            if self.n < N {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
    }
    fn pop(&mut self) {
        self.n = self.n.saturating_sub(1);
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    fn chars(&self) -> usize {
        self.as_str().chars().count()
    }
}

impl<const N: usize> Write for Text<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_str(s);
        Ok(())
    }
}

// ------------------------------------------------------------- números

fn pow10(n: i32) -> f64 {
    let mut r = 1.0;
    for _ in 0..n.abs() {
        r *= 10.0;
    }
    if n < 0 { 1.0 / r } else { r }
}

fn pow10_u64(n: i32) -> u64 {
    let mut r = 1u64;
    for _ in 0..n {
        r *= 10;
    }
    r
}

/// Raiz quadrada por Newton (o `core` não tem sqrt). Escala o valor para perto de 1
/// antes, para convergir rápido mesmo com números enormes ou minúsculos.
fn sqrt(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let (mut y, mut scale) = (x, 1.0);
    while y > 1.0e4 {
        y /= 100.0;
        scale *= 10.0;
    }
    while y < 1.0e-4 {
        y *= 100.0;
        scale /= 10.0;
    }
    let mut g = if y > 1.0 { y } else { 1.0 };
    for _ in 0..60 {
        g = 0.5 * (g + y / g);
    }
    g * scale
}

/// (mantissa com `sig` dígitos, expoente decimal) de `a` > 0.
fn mantissa(a: f64, e: i32, sig: i32) -> (u64, i32) {
    let mut e = e;
    loop {
        let scale = e - (sig - 1);
        let v = if scale >= 0 { a / pow10(scale) } else { a * pow10(-scale) };
        let m = (v + 0.5) as u64;
        if m >= pow10_u64(sig) {
            return (m / 10, e + 1); // arredondou para a potência de 10 seguinte
        }
        if m < pow10_u64(sig - 1) && e > -330 {
            e -= 1; // expoente estimado alto demais
            continue;
        }
        return (m, e);
    }
}

/// Número -> texto, com 10 dígitos significativos (7 em notação científica) e sem
/// zeros inúteis no fim: 0.30000000000000004 -> "0.3", 1/3 -> "0.3333333333".
fn fmt_num(x: f64) -> Text<32> {
    let mut out = Text::<32>::new();
    if x != x || x > 1.0e300 || x < -1.0e300 {
        out.push_str("ERRO");
        return out;
    }
    if x == 0.0 {
        out.push_str("0");
        return out;
    }
    let neg = x < 0.0;
    let a = if neg { -x } else { x };
    // expoente decimal: 10^e <= a < 10^(e+1)
    let (mut e, mut t) = (0i32, a);
    while t >= 10.0 {
        t /= 10.0;
        e += 1;
    }
    while t < 1.0 {
        t *= 10.0;
        e -= 1;
    }
    let mut sci = !(-5..10).contains(&e);
    let (mut m, mut e2) = mantissa(a, e, if sci { 7 } else { 10 });
    if !sci && e2 >= 10 {
        sci = true;
        (m, e2) = mantissa(a, e, 7);
    }
    let sig = if sci { 7 } else { 10 } as usize;
    let mut ds = [b'0'; 12];
    let mut rest = m;
    for i in (0..sig).rev() {
        ds[i] = b'0' + (rest % 10) as u8;
        rest /= 10;
    }
    if neg {
        out.push_str("-");
    }
    // Tira os zeros do fim da parte fracionária.
    let strip = |from: usize| -> usize {
        let mut end = sig;
        while end > from && ds[end - 1] == b'0' {
            end -= 1;
        }
        end
    };
    let mut one = [0u8; 1];
    let mut put = |out: &mut Text<32>, b: u8| {
        one[0] = b;
        out.push_str(core::str::from_utf8(&one).unwrap_or(""));
    };
    if sci {
        put(&mut out, ds[0]);
        let end = strip(1);
        if end > 1 {
            put(&mut out, b'.');
            for &d in &ds[1..end] {
                put(&mut out, d);
            }
        }
        put(&mut out, b'E');
        if e2 < 0 {
            put(&mut out, b'-');
        }
        let _ = write!(out, "{}", e2.unsigned_abs());
    } else if e >= 0 {
        let int_end = e as usize + 1;
        for &d in &ds[..int_end] {
            put(&mut out, d);
        }
        let end = strip(int_end);
        if end > int_end {
            put(&mut out, b'.');
            for &d in &ds[int_end..end] {
                put(&mut out, d);
            }
        }
    } else {
        put(&mut out, b'0');
        put(&mut out, b'.');
        for _ in 0..(-e - 1) {
            put(&mut out, b'0');
        }
        let end = strip(0);
        for &d in &ds[..end] {
            put(&mut out, d);
        }
    }
    out
}

fn apply(op: u8, a: f64, b: f64) -> Option<f64> {
    let r = match op {
        b'+' => a + b,
        b'-' => a - b,
        b'*' => a * b,
        b'/' => {
            if b == 0.0 {
                return None;
            }
            a / b
        }
        _ => return None,
    };
    (r == r && r < 1.0e300 && r > -1.0e300).then_some(r)
}

// -------------------------------------------------------- dígitos grandes

type Glyph = [&'static str; 7];

const G0: Glyph = [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."];
const G1: Glyph = ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."];
const G2: Glyph = [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"];
const G3: Glyph = [".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###."];
const G4: Glyph = ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."];
const G5: Glyph = ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."];
const G6: Glyph = ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."];
const G7: Glyph = ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."];
const G8: Glyph = [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."];
const G9: Glyph = [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."];
const GDOT: Glyph = ["..", "..", "..", "..", "..", "##", "##"];
const GMINUS: Glyph = [".....", ".....", ".....", "#####", ".....", ".....", "....."];
const GE: Glyph = ["#####", "#....", "#....", "####.", "#....", "#....", "#####"];
const GR: Glyph = ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"];
const GO: Glyph = [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."];
const GSP: Glyph = ["...", "...", "...", "...", "...", "...", "..."];

fn glyph(c: char) -> &'static Glyph {
    match c {
        '0' => &G0,
        '1' => &G1,
        '2' => &G2,
        '3' => &G3,
        '4' => &G4,
        '5' => &G5,
        '6' => &G6,
        '7' => &G7,
        '8' => &G8,
        '9' => &G9,
        '.' => &GDOT,
        '-' => &GMINUS,
        'E' => &GE,
        'R' => &GR,
        'O' => &GO,
        _ => &GSP,
    }
}

/// Largura (em colunas da tela) do texto desenhado com os dígitos grandes.
fn big_width(text: &str) -> usize {
    let n: usize = text.chars().map(|c| glyph(c)[0].len() + 1).sum();
    n.saturating_sub(1)
}

fn big_row(text: &str, row: usize, out: &mut Text<512>) {
    for c in text.chars() {
        for p in glyph(c)[row].chars() {
            out.push_str(if p == '#' { "\u{2588}" } else { " " });
        }
        out.push_str(" ");
    }
}

// ------------------------------------------------------------ calculadora

struct Calc {
    acc: f64,
    op: Option<u8>,
    entry: Text<16>,
    entering: bool,
    /// Logo depois de um operador: outro operador só troca o anterior.
    after_op: bool,
    shown: f64,
    mem: f64,
    ans: f64,
    error: bool,
    msg: &'static str,
    tape: [Text<56>; TAPE],
    tape_n: usize,
}

impl Calc {
    fn new() -> Self {
        Calc {
            acc: 0.0,
            op: None,
            entry: Text::new(),
            entering: false,
            after_op: false,
            shown: 0.0,
            mem: 0.0,
            ans: 0.0,
            error: false,
            msg: "",
            tape: [const { Text::new() }; TAPE],
            tape_n: 0,
        }
    }

    fn value(&self) -> f64 {
        if self.entering { self.entry.as_str().parse::<f64>().unwrap_or(0.0) } else { self.shown }
    }

    fn fail(&mut self, msg: &'static str) {
        self.error = true;
        self.msg = msg;
        self.op = None;
        self.entering = false;
    }

    fn clear_all(&mut self) {
        self.acc = 0.0;
        self.op = None;
        self.entry.clear();
        self.entering = false;
        self.after_op = false;
        self.shown = 0.0;
        self.error = false;
        self.msg = "";
    }

    fn digit(&mut self, d: u8) {
        if self.error {
            return;
        }
        if !self.entering {
            self.entry.clear();
            self.entering = true;
        }
        self.after_op = false;
        let digits = self.entry.as_str().bytes().filter(u8::is_ascii_digit).count();
        if self.entry.as_str() == "0" && d != b'.' {
            self.entry.clear(); // sem zero à esquerda
        } else if self.entry.as_str() == "-0" && d != b'.' {
            self.entry.pop();
        }
        if d == b'.' {
            if self.entry.as_str().contains('.') {
                return;
            }
            if self.entry.as_str().is_empty() || self.entry.as_str() == "-" {
                self.entry.push_str("0");
            }
            self.entry.push_str(".");
        } else if digits < MAX_DIGITS {
            let one = [d];
            self.entry.push_str(core::str::from_utf8(&one).unwrap_or(""));
        }
    }

    fn backspace(&mut self) {
        if self.error || !self.entering {
            return;
        }
        self.entry.pop();
        if self.entry.as_str().is_empty() || self.entry.as_str() == "-" {
            self.entry.clear();
            self.entry.push_str("0");
        }
    }

    fn sign(&mut self) {
        if self.error {
            return;
        }
        if self.entering {
            if self.entry.as_str().starts_with('-') {
                let rest: Text<16> = {
                    let mut t = Text::new();
                    t.push_str(&self.entry.as_str()[1..]);
                    t
                };
                self.entry = rest;
            } else if self.entry.as_str() != "0" {
                let mut t = Text::<16>::new();
                t.push_str("-");
                t.push_str(self.entry.as_str());
                self.entry = t;
            }
        } else {
            self.shown = -self.shown;
        }
    }

    fn clear_entry(&mut self) {
        self.error = false;
        self.msg = "";
        self.entering = false;
        self.shown = 0.0;
    }

    fn press_op(&mut self, op: u8) {
        if self.error {
            return;
        }
        if self.op.is_some() && self.after_op {
            self.op = Some(op); // trocou de ideia: só substitui o operador
            return;
        }
        let cur = self.value();
        let acc = match self.op {
            Some(prev) => match apply(prev, self.acc, cur) {
                Some(v) => v,
                None => return self.fail("Erro: divisao por zero ou numero grande demais"),
            },
            None => cur,
        };
        self.acc = acc;
        self.shown = acc;
        self.entering = false;
        self.op = Some(op);
        self.after_op = true;
    }

    fn equals(&mut self) {
        if self.error {
            return;
        }
        let cur = self.value();
        if let Some(p) = self.op {
            match apply(p, self.acc, cur) {
                Some(r) => {
                    self.log_tape(self.acc, p, cur, r);
                    self.shown = r;
                    self.acc = r;
                    self.ans = r;
                }
                None => return self.fail("Erro: divisao por zero ou numero grande demais"),
            }
            self.op = None;
        } else {
            self.shown = cur;
            self.ans = cur;
        }
        self.entering = false;
        self.after_op = false;
    }

    fn log_tape(&mut self, a: f64, op: u8, b: f64, r: f64) {
        if self.tape_n == TAPE {
            for i in 1..TAPE {
                let line = Text::<56> { b: self.tape[i].b, n: self.tape[i].n };
                self.tape[i - 1] = line;
            }
            self.tape_n -= 1;
        }
        let t = &mut self.tape[self.tape_n];
        t.clear();
        let opc = [op];
        let _ = write!(
            t,
            "{} {} {} = {}",
            fmt_num(a).as_str(),
            core::str::from_utf8(&opc).unwrap_or("?"),
            fmt_num(b).as_str(),
            fmt_num(r).as_str()
        );
        self.tape_n += 1;
    }

    fn set_value(&mut self, v: f64) {
        self.shown = v;
        self.entering = false;
        self.after_op = false;
    }

    fn sqrt_key(&mut self) {
        let v = self.value();
        if self.error {
            return;
        }
        if v < 0.0 {
            return self.fail("Erro: raiz de numero negativo");
        }
        self.set_value(sqrt(v));
    }

    fn square_key(&mut self) {
        let v = self.value();
        if self.error {
            return;
        }
        match apply(b'*', v, v) {
            Some(r) => self.set_value(r),
            None => self.fail("Erro: numero grande demais"),
        }
    }

    fn inverse_key(&mut self) {
        let v = self.value();
        if self.error {
            return;
        }
        match apply(b'/', 1.0, v) {
            Some(r) => self.set_value(r),
            None => self.fail("Erro: divisao por zero"),
        }
    }

    fn percent_key(&mut self) {
        let v = self.value();
        if self.error {
            return;
        }
        // 200 + 10 % = 200 + 20; sozinho, 10 % = 0,1.
        let r = match self.op {
            Some(b'+') | Some(b'-') => self.acc * v / 100.0,
            _ => v / 100.0,
        };
        self.set_value(r);
    }

    fn mem_add(&mut self, sign: f64) {
        if self.error {
            return;
        }
        let v = self.value();
        self.mem += sign * v;
        self.set_value(v);
    }

    /// Tecla do teclado do Pi. Retorna true se a tela precisa ser redesenhada.
    fn key(&mut self, c: u8) -> bool {
        match c {
            b'0'..=b'9' => self.digit(c),
            b'.' | b',' => self.digit(b'.'),
            b'+' | b'-' | b'*' | b'/' => self.press_op(c),
            b'x' | b'X' => self.press_op(b'*'),
            b'\n' | b'=' => self.equals(),
            0x08 => self.backspace(),
            0x1b | b'c' | b'C' => self.clear_all(),
            b'n' | b'N' => self.sign(),
            b'r' | b'R' => self.sqrt_key(),
            b's' | b'S' => self.square_key(),
            b'i' | b'I' => self.inverse_key(),
            b'p' | b'P' => {
                if !self.error {
                    self.set_value(PI);
                }
            }
            b'%' => self.percent_key(),
            _ => return false,
        }
        true
    }

    /// Tecla do D6, na ordem visual (0 = canto superior esquerdo).
    fn deck_key(&mut self, pos: usize) {
        match pos {
            0 => self.mem = 0.0,                                    // MC
            1 => {
                if !self.error {
                    self.set_value(self.mem)                        // MR
                }
            }
            2 => self.mem_add(1.0),                                 // M+
            3 => self.mem_add(-1.0),                                // M-
            4 => self.clear_all(),                                  // C
            5 => self.sqrt_key(),                                   // raiz
            6 => self.square_key(),                                 // x2
            7 => self.inverse_key(),                                // 1/x
            8 => self.sign(),                                       // +/-
            9 => self.percent_key(),                                // %
            10 => {} // Menu: tratado no laço principal (volta ao menu inicial)
            11 => {
                if !self.error {
                    self.set_value(self.ans)                        // Ans
                }
            }
            12 => self.backspace(),                                 // apagar
            13 => self.clear_entry(),                               // CE
            14 => self.equals(),                                    // =
            _ => {}
        }
    }

    // ------------------------------------------------------------- tela

    fn row(left: &str, right: &str) {
        let mut l = Text::<512>::new();
        l.push_str(left);
        let used = l.chars() + right.chars().count();
        for _ in 0..W.saturating_sub(used) {
            l.push_str(" ");
        }
        l.push_str(right);
        print!("{}\n", l.as_str());
    }

    /// Linha de separação com a largura da tela.
    fn rule() {
        let mut l = Text::<128>::new();
        for _ in 0..W {
            l.push_str("-");
        }
        print!("{}\n", l.as_str());
    }

    fn draw(&self, deck: bool) {
        print!("\x0b"); // cursor no topo: redesenha por cima
        let right = if self.mem != 0.0 { "[M]  " } else { "     " };
        let mut r = Text::<64>::new();
        r.push_str(right);
        r.push_str(if deck { "D6: conectado " } else { "D6: ausente   " });
        Self::row(" CALCULADORA  LeanOS", r.as_str());
        Self::rule();

        // Expressão pendente (ex.: "15 +").
        let mut expr = Text::<56>::new();
        if let Some(op) = self.op {
            let opc = [op];
            let _ = write!(expr, "{} {}  ", fmt_num(self.acc).as_str(), core::str::from_utf8(&opc).unwrap_or("?"));
        }
        Self::row("", expr.as_str());

        // Visor com dígitos grandes, alinhado à direita.
        let mut show = Text::<32>::new();
        if self.error {
            show.push_str("ERRO");
        } else if self.entering {
            show.push_str(self.entry.as_str());
        } else {
            show.push_str(fmt_num(self.shown).as_str());
        }
        let width = big_width(show.as_str());
        for row in 0..7 {
            let mut line = Text::<512>::new();
            for _ in 0..W.saturating_sub(width + 2) {
                line.push_str(" ");
            }
            big_row(show.as_str(), row, &mut line);
            let pad = W.saturating_sub(line.chars());
            for _ in 0..pad {
                line.push_str(" ");
            }
            print!("{}\n", line.as_str());
        }
        Self::row("", "");
        Self::rule();

        Self::row(" Fita (ultimas operacoes):", "");
        for i in 0..TAPE {
            let mut t = Text::<64>::new();
            if i < self.tape_n {
                t.push_str("   ");
                t.push_str(self.tape[i].as_str());
            }
            Self::row(t.as_str(), "");
        }
        Self::rule();
        Self::row(" Teclado: 0-9 . + - * /   Enter ou = igual   Backspace apaga   Esc zera", "");
        Self::row(" Atalhos: n = +/-   r = raiz   s = x2   i = 1/x   p = pi   % = percentual", "");
        Self::row(" Voltar ao menu: tecla Menu do D6 (sem o D6 ligado: tecla q)", "");
        Self::row("", "");
        Self::row(" Teclas do D6 (funcoes):", "");
        Self::row("    [ MC ] [ MR ] [ M+ ] [ M- ] [ C  ]", "");
        Self::row("    [ rz ] [ x2 ] [ 1/x] [+/-] [ %  ]", "");
        Self::row("    [Menu] [ Ans] [ DEL] [ CE ] [ =  ]", "");
        Self::row("", "");
        Self::row(if self.error { self.msg } else { "" }, "");
    }
}

// ----------------------------------------------------------------- D6

fn send_icons() {
    ulib::deck_brightness(80);
    ulib::deck_clear();
    for (pos, img) in ICONS.iter().enumerate() {
        ulib::deck_image(pos, img);
    }
    ulib::deck_commit();
}

fn main() {
    let mut calc = Calc::new();
    let mut deck_ready = false;
    let mut last_check = 0u64;
    while ulib::deck_event().is_some() {} // descarta toques que sobraram do menu
    print!("\x0c");
    calc.draw(false);
    loop {
        let mut redraw = false;
        // O D6 pode ser ligado ou desligado a qualquer momento.
        let now = ulib::uptime_ms();
        if now.saturating_sub(last_check) >= 1000 || last_check == 0 {
            last_check = now.max(1);
            let present = ulib::deck_present();
            if present && !deck_ready {
                send_icons();
                deck_ready = true;
                redraw = true;
            } else if !present && deck_ready {
                deck_ready = false;
                redraw = true;
            }
        }
        let mut idle = true;
        if let Some(c) = ulib::try_getchar() {
            idle = false;
            // A navegação entre aplicativos é pelo D6; o teclado só serve de
            // plano B quando o D6 não está ligado (senão ficaria preso aqui).
            if (c == b'q' || c == b'Q') && !ulib::deck_present() {
                break;
            }
            redraw |= calc.key(c);
        }
        if let Some((pos, pressed)) = ulib::deck_event() {
            idle = false;
            if pressed {
                if pos == 10 {
                    break; // tecla Menu
                }
                calc.deck_key(pos);
                redraw = true;
            }
        }
        if redraw {
            calc.draw(deck_ready);
        } else if idle {
            ulib::sleep(10);
        }
    }
    if deck_ready {
        ulib::deck_clear();
        ulib::deck_commit();
        for _ in 0..100 {
            if ulib::deck_pending() == 0 {
                break;
            }
            ulib::sleep(20);
        }
    }
    // A tela não é apagada: o menu guarda a última tela para o app de screenshot.
}
