//! Sistema de desenho do app cadeia: texto anti-aliased por atlas de glifos (scripts/make-fontes.py) e formas com
//! borda suave (painéis arredondados com gradiente, sombras, anéis de arco, discos, traços), tudo composto por alfa
//! direto no back buffer (0x00RRGGBB). Nada animado: o app só redesenha por evento.
use alloc::vec::Vec;

const FNT: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/cadeia/fontes.pak"));

// ---- paleta (fundo profundo, cinzas frios, um acento azul e um âmbar; verde/vermelho só para estado)
pub const T1: u32 = 0xECEFF6; // texto principal
pub const T2: u32 = 0x9AA3B8; // texto secundário
pub const T3: u32 = 0x5F6880; // texto terciário / rótulos apagados
pub const AC: u32 = 0x4DA3FF; // acento principal
pub const AC2: u32 = 0xFFB547; // acento secundário (âmbar)
pub const ON: u32 = 0x3BE08A;
pub const ERRO: u32 = 0xFF5468;
pub const AVISO: u32 = 0xF7B638;
pub const PAINEL_T: u32 = 0x161D2E; // gradiente dos painéis
pub const PAINEL_B: u32 = 0x0F1522;
pub const LINHA: u32 = 0x2A3349;

/// Estilos da escala tipográfica (tamanho a 720 e a 1080 linhas, peso).
#[derive(Clone, Copy, PartialEq)]
pub enum Est {
    Mini,   // legendas, versão
    Rotulo, // rótulos em caixa-alta espaçada
    Corpo,  // texto corrido, listas
    Valor,  // valores e nomes
    Titulo, // títulos de painel
    Grande, // números grandes
}

fn spec(e: Est, alta: bool) -> (u16, u8) {
    let (a, b, n) = match e {
        Est::Mini => (11, 14, 0),
        Est::Rotulo => (11, 14, 1),
        Est::Corpo => (14, 20, 0),
        Est::Valor => (16, 24, 1),
        Est::Titulo => (22, 32, 1),
        Est::Grande => (32, 48, 1),
    };
    (if alta { b } else { a }, n)
}

struct Glifo {
    cp: u32,
    x: u16,
    y: u16,
    w: u8,
    h: u8,
    dx: i8,
    dy: i8,
    adv: u8,
}

struct Fonte {
    tam: u16,
    neg: u8,
    asc: i16,
    linha: u16,
    larg: usize,
    alt: usize,
    off: usize,
    len: usize,
    glifos: Vec<Glifo>, // ordenados por codepoint (o script grava em ordem dos caracteres: ordena-se ao abrir)
    kern: Vec<(u16, u16, i8)>,
    alfa: Option<Vec<u8>>,
}

fn u16_(o: usize) -> u16 {
    u16::from_le_bytes([FNT[o], FNT[o + 1]])
}
fn u32_(o: usize) -> u32 {
    u32::from_le_bytes([FNT[o], FNT[o + 1], FNT[o + 2], FNT[o + 3]])
}

pub struct Ui {
    fontes: Vec<Fonte>,
    pub alta: bool, // tela de 1080 linhas (Pi) ou menor (QEMU 720)
    fundo: Vec<u32>,
    fundo_wh: (i32, i32),
}

impl Ui {
    pub fn abre() -> Ui {
        let mut fontes = Vec::new();
        if FNT.len() > 8 && &FNT[..4] == b"FNT1" {
            let n = u32_(4) as usize;
            let mut o = 8;
            for _ in 0..n {
                let tam = u16_(o);
                let neg = FNT[o + 2];
                let asc = u16_(o + 4) as i16;
                let linha = u16_(o + 8);
                let ng = u16_(o + 10) as usize;
                let nk = u16_(o + 12) as usize;
                let larg = u16_(o + 14) as usize;
                let alt = u16_(o + 16) as usize;
                let off = u32_(o + 20) as usize;
                let len = u32_(o + 24) as usize;
                o += 28;
                let mut glifos = Vec::with_capacity(ng);
                for _ in 0..ng {
                    glifos.push(Glifo {
                        cp: u32_(o),
                        x: u16_(o + 4),
                        y: u16_(o + 6),
                        w: FNT[o + 8],
                        h: FNT[o + 9],
                        dx: FNT[o + 10] as i8,
                        dy: FNT[o + 11] as i8,
                        adv: FNT[o + 12],
                    });
                    o += 14;
                }
                glifos.sort_by_key(|g| g.cp);
                let mut kern = Vec::with_capacity(nk);
                for _ in 0..nk {
                    kern.push((u16_(o), u16_(o + 2), FNT[o + 4] as i8));
                    o += 6;
                }
                fontes.push(Fonte { tam, neg, asc, linha, larg, alt, off, len, glifos, kern, alfa: None });
            }
        }
        Ui { fontes, alta: false, fundo: Vec::new(), fundo_wh: (0, 0) }
    }

    /// Ajusta à resolução (1080 linhas = Pi; menos = QEMU).
    pub fn tela(&mut self, _w: i32, h: i32) {
        self.alta = h >= 1000;
    }
    /// Escala de layout: 1.0 a 720 linhas, 1.5 a 1080.
    pub fn k(&self) -> f32 {
        if self.alta { 1.5 } else { 1.0 }
    }
    pub fn px(&self, v: i32) -> i32 {
        if self.alta { v * 3 / 2 } else { v }
    }

    fn fonte(&mut self, e: Est) -> Option<usize> {
        let (t, n) = spec(e, self.alta);
        let i = self.fontes.iter().position(|f| f.tam == t && f.neg == n)?;
        if self.fontes[i].alfa.is_none() {
            let f = &self.fontes[i];
            // o decodificador do app começa nos dados: pula o cabeçalho QOI de 14 bytes
            let px = crate::qoi(FNT.get(f.off + 14..f.off + f.len)?, f.larg * f.alt);
            let a: Vec<u8> = px.iter().map(|v| (v >> 24) as u8).collect();
            self.fontes[i].alfa = Some(a);
        }
        Some(i)
    }

    /// Altura da linha e ascendente do estilo.
    pub fn metricas(&mut self, e: Est) -> (i32, i32) {
        match self.fonte(e) {
            Some(i) => (self.fontes[i].linha as i32, self.fontes[i].asc as i32),
            None => (16, 12),
        }
    }

    /// Largura do texto (com o espaçamento extra `trk` entre letras).
    pub fn largura(&mut self, e: Est, s: &str, trk: i32) -> i32 {
        let Some(i) = self.fonte(e) else { return 0 };
        let f = &self.fontes[i];
        let mut x = 0;
        let mut ant = 0u32;
        for ch in s.chars() {
            let cp = ch as u32;
            x += kern(f, ant, cp);
            if let Ok(k) = f.glifos.binary_search_by_key(&cp, |g| g.cp) {
                x += f.glifos[k].adv as i32 + trk;
            } else {
                x += f.tam as i32 / 2 + trk;
            }
            ant = cp;
        }
        x - if s.is_empty() { 0 } else { trk }
    }

    /// Texto com o topo da linha em `y`; devolve a largura. `trk` = espaçamento extra entre letras (rótulos).
    pub fn texto(&mut self, b: &mut [u32], bw: i32, bh: i32, x: i32, y: i32, e: Est, s: &str, cor: u32, trk: i32) -> i32 {
        let Some(i) = self.fonte(e) else { return 0 };
        let f = &self.fontes[i];
        let alfa = f.alfa.as_ref().unwrap();
        let mut cx = x;
        let mut ant = 0u32;
        for ch in s.chars() {
            let cp = ch as u32;
            cx += kern(f, ant, cp);
            ant = cp;
            let Ok(k) = f.glifos.binary_search_by_key(&cp, |g| g.cp) else {
                cx += f.tam as i32 / 2 + trk;
                continue;
            };
            let g = &f.glifos[k];
            let (gx, gy) = (cx + g.dx as i32, y + g.dy as i32);
            for yy in 0..g.h as i32 {
                let py = gy + yy;
                if py < 0 || py >= bh {
                    continue;
                }
                let fo = (g.y as usize + yy as usize) * f.larg + g.x as usize;
                let lo = (py * bw) as usize;
                for xx in 0..g.w as i32 {
                    let px = gx + xx;
                    if px < 0 || px >= bw {
                        continue;
                    }
                    let a = alfa[fo + xx as usize] as u32;
                    if a != 0 {
                        let d = &mut b[lo + px as usize];
                        *d = mistura(*d, cor, a);
                    }
                }
            }
            cx += g.adv as i32 + trk;
        }
        cx - x
    }

    /// Texto alinhado à direita em `xr`.
    pub fn texto_d(&mut self, b: &mut [u32], bw: i32, bh: i32, xr: i32, y: i32, e: Est, s: &str, cor: u32, trk: i32) -> i32 {
        let l = self.largura(e, s, trk);
        self.texto(b, bw, bh, xr - l, y, e, s, cor, trk)
    }

    /// Fundo atmosférico (gradiente azul-noite, nebulosa sutil, estrelas, granulado, vinheta): calculado uma vez por
    /// tamanho de tela e copiado a cada quadro.
    /// `cromo` desenha por cima, uma vez por tamanho de tela, o que nunca muda (moldura do cabeçalho etc.).
    pub fn fundo(&mut self, b: &mut [u32], w: i32, h: i32, cromo: impl FnOnce(&mut Sup, &Ui)) {
        if self.fundo_wh != (w, h) {
            let mut f = gera_fundo(w, h);
            cromo(&mut Sup { b: &mut f, w, h }, self);
            self.fundo = f;
            self.fundo_wh = (w, h);
        }
        let n = (w * h) as usize;
        b[..n].copy_from_slice(&self.fundo[..n]);
    }
}

fn kern(f: &Fonte, a: u32, b: u32) -> i32 {
    if f.kern.is_empty() || a == 0 || a > 0xFFFF || b > 0xFFFF {
        return 0;
    }
    match f.kern.binary_search_by_key(&(a as u16, b as u16), |k| (k.0, k.1)) {
        Ok(i) => f.kern[i].2 as i32,
        Err(_) => 0,
    }
}

/// `c` sobre `d` com cobertura `a` (0..255).
#[inline]
pub fn mistura(d: u32, c: u32, a: u32) -> u32 {
    if a >= 255 {
        return c & 0xFF_FFFF;
    }
    if a == 0 {
        return d;
    }
    // (x*(255-a) + y*a) / 255 sem divisão: (v + 128 + ((v + 128) >> 8)) >> 8 é exato para v <= 65025
    let m = |sh: u32| {
        let (x, y) = ((d >> sh) & 255, (c >> sh) & 255);
        let v = x * (255 - a) + y * a + 128;
        ((v + (v >> 8)) >> 8) << sh
    };
    m(16) | m(8) | m(0)
}

#[inline]
pub fn raiz(x: f32) -> f32 {
    let r: f32;
    unsafe { core::arch::asm!("fsqrt {0:s}, {1:s}", out(vreg) r, in(vreg) x) };
    r
}

/// atan2 aproximado (erro < 0,005 rad).
pub fn atan2(y: f32, x: f32) -> f32 {
    const PI: f32 = core::f32::consts::PI;
    let ax = if x < 0.0 { -x } else { x };
    let ay = if y < 0.0 { -y } else { y };
    if ax < 1e-9 && ay < 1e-9 {
        return 0.0;
    }
    let (a, inv) = if ax > ay { (ay / ax, false) } else { (ax / ay, true) };
    let s = a * a;
    let mut r = ((-0.046496474 * s + 0.15931422) * s - 0.32762277) * s * a + a;
    if inv {
        r = PI / 2.0 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 { -r } else { r }
}

fn lerp_cor(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let m = |sh: u32| {
        let (x, y) = (((a >> sh) & 255) as f32, ((b >> sh) & 255) as f32);
        ((x + (y - x) * t + 0.5) as u32) << sh
    };
    m(16) | m(8) | m(0)
}

/// Distância com sinal a um retângulo arredondado (centro cx,cy; meias medidas hx,hy; raio r).
#[inline]
fn sdf_ret(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    let (mx, my) = (qx.max(0.0), qy.max(0.0));
    let fora = if mx > 0.0 || my > 0.0 { raiz(mx * mx + my * my) } else { 0.0 };
    fora + qx.max(qy).min(0.0) - r
}

/// Superfície de desenho: o back buffer com largura e altura.
pub struct Sup<'a> {
    pub b: &'a mut [u32],
    pub w: i32,
    pub h: i32,
}

impl<'a> Sup<'a> {
    #[inline]
    fn poe(&mut self, x: i32, y: i32, c: u32, a: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h && a > 0 {
            let i = (y * self.w + x) as usize;
            self.b[i] = if a >= 255 { c } else { mistura(self.b[i], c, a) };
        }
    }

    /// Painel arredondado com gradiente vertical (topo -> base) e opacidade `op` (0..255).
    pub fn painel(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, topo: u32, base: u32, op: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let (cx, cy, hx, hy, rf) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0, w as f32 / 2.0, h as f32 / 2.0, r as f32);
        let (xa, xb) = (x.max(0), (x + w).min(self.w));
        for yy in y.max(0)..(y + h).min(self.h) {
            let cor = lerp_cor(topo, base, (yy - y) as f32 / h as f32);
            let canto_y = yy < y + r || yy >= y + h - r;
            if op >= 255 {
                // opaco: o miolo da linha é um fill; só os cantos são calculados pixel a pixel
                let (ia, ib) = if canto_y { ((x + r).max(xa), (x + w - r).min(xb)) } else { (xa, xb) };
                if ib > ia {
                    let o = (yy * self.w) as usize;
                    self.b[o + ia as usize..o + ib as usize].fill(cor);
                }
                if !canto_y {
                    continue;
                }
                for xx in (xa..ia).chain(ib.max(ia)..xb) {
                    let d = sdf_ret(xx as f32 + 0.5, yy as f32 + 0.5, cx, cy, hx, hy, rf);
                    self.poe(xx, yy, cor, ((0.5 - d).clamp(0.0, 1.0) * 255.0) as u32);
                }
                continue;
            }
            for xx in xa..xb {
                let a = if canto_y && (xx < x + r || xx >= x + w - r) {
                    let d = sdf_ret(xx as f32 + 0.5, yy as f32 + 0.5, cx, cy, hx, hy, rf);
                    ((0.5 - d).clamp(0.0, 1.0) * op as f32) as u32
                } else {
                    op
                };
                self.poe(xx, yy, cor, a);
            }
        }
    }

    /// Contorno arredondado de espessura `e` (anti-aliased).
    pub fn contorno(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, e: f32, cor: u32, op: u32) {
        let (cx, cy, hx, hy, rf) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0, w as f32 / 2.0, h as f32 / 2.0, r as f32);
        let m = (e + 0.999) as i32 + 1;
        for yy in (y - 1).max(0)..(y + h + 1).min(self.h) {
            let borda_y = yy < y + r + m || yy >= y + h - r - m;
            for xx in (x - 1).max(0)..(x + w + 1).min(self.w) {
                if !borda_y && xx > x + m && xx < x + w - m - 1 {
                    continue;
                }
                let d = sdf_ret(xx as f32 + 0.5, yy as f32 + 0.5, cx, cy, hx, hy, rf);
                // faixa de espessura e para dentro da borda
                let c = (0.5 - (d + e / 2.0).abs() + e / 2.0).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.poe(xx, yy, cor, (c * op as f32) as u32);
                }
            }
        }
    }

    /// Sombra suave de um retângulo (desfoque `s` px, deslocada `dy` para baixo): separável, alfa = perfil(x) * perfil(y),
    /// sem raiz por pixel; o miolo (que fica sob o painel) é pulado.
    pub fn sombra(&mut self, x: i32, y: i32, w: i32, h: i32, _r: i32, s: i32, dy: i32, op: u32) {
        let s = s.max(1);
        let y = y + dy;
        // perfil: de 0 (fora, a s px da borda) a 255 (s px para dentro), smoothstep
        let n = (2 * s) as usize;
        let mut pf = [0u16; 256];
        let n = n.min(255);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            pf[i] = ((t * t * (3.0 - 2.0 * t)) * 255.0) as u16;
        }
        let perfil = |d: i32| -> u32 {
            // d = distância para dentro da borda + s (0..2s)
            if d <= 0 { 0 } else if d as usize >= n { 255 } else { pf[d as usize] as u32 }
        };
        for yy in (y - s).max(0)..(y + h + s).min(self.h) {
            let ay = perfil((yy - (y - s)).min((y + h + s) - 1 - yy));
            if ay == 0 {
                continue;
            }
            let meio = ay == 255;
            let mut xx = (x - s).max(0);
            let xfim = (x + w + s).min(self.w);
            while xx < xfim {
                if meio && xx == x + s {
                    xx = (x + w - s).max(xx + 1); // pula o miolo
                    continue;
                }
                let ax = perfil((xx - (x - s)).min((x + w + s) - 1 - xx));
                let a = ax * ay / 255 * op / 255;
                self.poe(xx, yy, 0x000000, a);
                xx += 1;
            }
        }
    }

    /// Painel completo: sombra, corpo com gradiente, realce de 1 px no topo e contorno fino.
    pub fn cartao(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, sel: bool) {
        self.sombra(x, y, w, h, r, r + 6, 4, 150);
        self.painel(x, y, w, h, r, if sel { 0x1C2A44 } else { PAINEL_T }, if sel { 0x142038 } else { PAINEL_B }, 255);
        self.contorno(x, y, w, h, r, 1.0, if sel { AC } else { LINHA }, if sel { 230 } else { 255 });
        // realce: linha clara no topo, dentro do contorno
        for xx in x + r..x + w - r {
            self.poe(xx, y + 1, 0xFFFFFF, 18);
        }
    }

    /// Disco anti-aliased.
    pub fn disco(&mut self, cx: f32, cy: f32, r: f32, cor: u32, op: u32) {
        let (x0, x1, y0, y1) = ((cx - r - 1.0) as i32, (cx + r + 2.0) as i32, (cy - r - 1.0) as i32, (cy + r + 2.0) as i32);
        for yy in y0.max(0)..y1.min(self.h) {
            for xx in x0.max(0)..x1.min(self.w) {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let d = raiz(dx * dx + dy * dy) - r;
                let c = (0.5 - d).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.poe(xx, yy, cor, (c * op as f32) as u32);
                }
            }
        }
    }

    /// Brilho radial (LED, halo): alfa cai do centro até `r`.
    pub fn brilho(&mut self, cx: f32, cy: f32, r: f32, cor: u32, op: u32) {
        let (x0, x1, y0, y1) = ((cx - r) as i32, (cx + r + 1.0) as i32, (cy - r) as i32, (cy + r + 1.0) as i32);
        for yy in y0.max(0)..y1.min(self.h) {
            for xx in x0.max(0)..x1.min(self.w) {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let t = (1.0 - raiz(dx * dx + dy * dy) / r).clamp(0.0, 1.0);
                if t > 0.0 {
                    self.poe(xx, yy, cor, (t * t * op as f32) as u32);
                }
            }
        }
    }

    /// Anel de arco (como os botões de valor): trilha de 270° e a parte `frac` (0..1) acesa, a partir de 135°.
    pub fn anel(&mut self, cx: f32, cy: f32, r: f32, e: f32, frac: f32, cor: u32, trilha: u32) {
        const PI: f32 = core::f32::consts::PI;
        let a0 = 0.75 * PI; // 135° (embaixo à esquerda), sentido horário na tela
        let span = 1.5 * PI;
        let f = frac.clamp(0.0, 1.0);
        let ext = r + e;
        let (x0, x1, y0, y1) = ((cx - ext - 1.0) as i32, (cx + ext + 2.0) as i32, (cy - ext - 1.0) as i32, (cy + ext + 2.0) as i32);
        for yy in y0.max(0)..y1.min(self.h) {
            for xx in x0.max(0)..x1.min(self.w) {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let dist = raiz(dx * dx + dy * dy);
                let c = (e / 2.0 + 0.5 - (dist - r).abs()).clamp(0.0, 1.0);
                if c <= 0.0 {
                    continue;
                }
                let mut ang = atan2(dy, dx) - a0;
                while ang < 0.0 {
                    ang += 2.0 * PI;
                }
                if ang > span {
                    continue;
                }
                let on = ang <= span * f;
                self.poe(xx, yy, if on { cor } else { trilha }, (c * 255.0) as u32);
            }
        }
    }

    /// Traço com pontas redondas (ícones de linha fina), espessura `e`.
    pub fn traco(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, e: f32, cor: u32, op: u32) {
        let (mnx, mxx, mny, mxy) = (x0.min(x1) - e, x0.max(x1) + e, y0.min(y1) - e, y0.max(y1) + e);
        let (vx, vy) = (x1 - x0, y1 - y0);
        let l2 = (vx * vx + vy * vy).max(1e-6);
        for yy in (mny as i32).max(0)..(mxy as i32 + 2).min(self.h) {
            for xx in (mnx as i32).max(0)..(mxx as i32 + 2).min(self.w) {
                let (px, py) = (xx as f32 + 0.5 - x0, yy as f32 + 0.5 - y0);
                let t = ((px * vx + py * vy) / l2).clamp(0.0, 1.0);
                let (qx, qy) = (px - vx * t, py - vy * t);
                let d = raiz(qx * qx + qy * qy) - e / 2.0;
                let c = (0.5 - d).clamp(0.0, 1.0);
                if c > 0.0 {
                    self.poe(xx, yy, cor, (c * op as f32) as u32);
                }
            }
        }
    }

    /// Escurece a área pela metade (fundo dos diálogos): um deslocamento por pixel.
    pub fn escurece(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            let o = (yy * self.w) as usize;
            for xx in x.max(0)..(x + w).min(self.w) {
                let d = &mut self.b[o + xx as usize];
                *d = (*d >> 1) & 0x7F7F7F;
            }
        }
    }

    /// Retângulo cheio com opacidade (sem AA: bordas alinhadas à grade).
    pub fn caixa(&mut self, x: i32, y: i32, w: i32, h: i32, cor: u32, op: u32) {
        let (xa, xb) = (x.max(0), (x + w).min(self.w));
        if op >= 255 && xb > xa {
            for yy in y.max(0)..(y + h).min(self.h) {
                let o = (yy * self.w) as usize;
                self.b[o + xa as usize..o + xb as usize].fill(cor & 0xFF_FFFF);
            }
            return;
        }
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.poe(xx, yy, cor, op);
            }
        }
    }

    /// Medidor vertical (custo do board): trilha arredondada e preenchimento de baixo para cima.
    pub fn medidor(&mut self, x: i32, y: i32, w: i32, h: i32, frac: f32, cor: u32) {
        self.painel(x, y, w, h, w / 2, 0x0A0E18, 0x0A0E18, 255);
        let f = frac.clamp(0.0, 1.0);
        let hh = ((h - 4) as f32 * f) as i32;
        if hh > 0 {
            self.painel(x + 2, y + h - 2 - hh, w - 4, hh, (w - 4) / 2, lerp_cor(cor, 0xFFFFFF, 0.25), cor, 255);
        }
    }

    /// Chave ON/OFF em pílula.
    pub fn pilula(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        let r = h / 2;
        self.painel(x, y, w, h, r, if on { 0x1E7A4C } else { 0x2A3042 }, if on { 0x16603B } else { 0x222736 }, 255);
        self.contorno(x, y, w, h, r, 1.0, if on { ON } else { 0x454D63 }, 200);
        let cx = if on { x + w - r } else { x + r } as f32;
        self.disco(cx, y as f32 + r as f32, r as f32 - 3.0, if on { 0xF4FFF8 } else { 0x9AA3B8 }, 255);
    }
}

fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x8DA6_B343) ^ y.wrapping_mul(0xD816_3841);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^ (h >> 16)
}

/// Fundo: azul-noite com duas manchas de nebulosa (violeta e azul-petróleo), estrelas esparsas, granulado e vinheta.
fn gera_fundo(w: i32, h: i32) -> Vec<u32> {
    let mut v = Vec::with_capacity((w * h) as usize);
    let (fw, fh) = (w as f32, h as f32);
    let neb = [(0.28 * fw, 0.62 * fh, 0.42 * fw, (0x6A, 0x2C, 0xB8), 0.20), (0.78 * fw, 0.38 * fh, 0.38 * fw, (0x0E, 0x7C, 0x9C), 0.16)];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            // base: gradiente vertical azul-noite
            let t = fy / fh;
            let mut r = 7.0 + 4.0 * t;
            let mut g = 10.0 + 4.0 * t;
            let mut b = 22.0 + 6.0 * (1.0 - t);
            for (nx, ny, nr, (cr, cg, cb), a) in neb {
                let (dx, dy) = (fx - nx, (fy - ny) * 1.6);
                let d2 = (dx * dx + dy * dy) / (nr * nr);
                if d2 < 1.0 {
                    let k = (1.0 - d2) * (1.0 - d2) * a;
                    r += cr as f32 * k;
                    g += cg as f32 * k;
                    b += cb as f32 * k;
                }
            }
            // vinheta
            let (vx, vy) = (fx / fw - 0.5, fy / fh - 0.5);
            let vin = (1.0 - (vx * vx + vy * vy) * 1.4).clamp(0.35, 1.0);
            r *= vin;
            g *= vin;
            b *= vin;
            // granulado e estrelas
            let hs = hash(x as u32, y as u32);
            let gr = ((hs & 7) as f32 - 3.5) * 0.6;
            r += gr;
            g += gr;
            b += gr;
            if hs % 1400 == 0 {
                let s = 60.0 + (hs >> 20 & 63) as f32 * 1.5;
                r += s * 0.8;
                g += s * 0.85;
                b += s;
            }
            let c = |x: f32| x.clamp(0.0, 255.0) as u32;
            v.push((c(r) << 16) | (c(g) << 8) | c(b));
        }
    }
    v
}

/// Seno e cosseno (polinômio; erro < 0,001), para ponteiros e arcos.
pub fn sin_(x: f32) -> f32 {
    const PI: f32 = core::f32::consts::PI;
    let mut a = x % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    } else if a < -PI {
        a += 2.0 * PI;
    }
    // Bhaskara refinado
    let s = if a < 0.0 { -1.0 } else { 1.0 };
    let a = a * s;
    let y = 16.0 * a * (PI - a) / (5.0 * PI * PI - 4.0 * a * (PI - a));
    s * y
}
pub fn cos_(x: f32) -> f32 {
    sin_(x + core::f32::consts::PI / 2.0)
}
