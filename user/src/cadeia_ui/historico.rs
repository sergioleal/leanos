//! Histórico de gravações do board (`{pasta}/rig_hist/rig-NNNN.txt` + `rig-NNNN.diff`) e diff unificado por
//! linhas (LCS), sem std. Gravar nunca sobrescreve o `rig.txt`: cada gravação cria um arquivo novo numerado e o
//! diff do `rig.txt` atual para ele; nada do histórico é apagado nem regravado.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write;

/// Pasta do histórico dentro da pasta do pacote (`/rig` ou `/dados/rig`).
pub const PASTA: &str = "rig_hist";
/// Limite de linhas do trecho que difere (depois de tirar o começo e o fim iguais): a tabela do LCS ocupa
/// (n + 1) x (m + 1) x 2 bytes; 2000 x 2000 = 8 MiB, dentro do heap do app.
pub const MAX_LINHAS: usize = 2000;

pub fn nome_txt(n: u32) -> String {
    format!("rig-{n:04}.txt")
}
pub fn nome_diff(n: u32) -> String {
    format!("rig-{n:04}.diff")
}

/// Número de uma entrada `rig-NNNN.txt` (só esse formato; o resto da pasta é ignorado).
fn numero(nome: &str) -> Option<u32> {
    let s = nome.strip_prefix("rig-")?.strip_suffix(".txt")?;
    if s.len() == 4 && s.bytes().all(|c| c.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

/// Versões gravadas, em ordem: (número, tamanho em bytes).
pub fn versoes(dir: &str) -> Vec<(u32, u64)> {
    let mut buf = vec![0u8; 16 * 1024];
    let p = format!("{dir}/{PASTA}");
    let mut v = Vec::new();
    if let Some(s) = ulib::readdir(&p, &mut buf) {
        for l in s.lines() {
            if let Some(n) = numero(l.trim()) {
                let tam = ulib::fs::stat(&format!("{p}/{}", nome_txt(n))).map(|x| x.0).unwrap_or(0);
                v.push((n, tam));
            }
        }
    }
    v.sort();
    v
}

/// Próximo número livre (o maior + 1; começa em 1). Nunca reaproveita um número.
pub fn proximo(dir: &str) -> u32 {
    versoes(dir).last().map(|x| x.0 + 1).unwrap_or(1)
}

/// Lê um arquivo de texto inteiro (até `max` bytes); None se não existe ou não é UTF-8.
pub fn le(path: &str, max: usize) -> Option<String> {
    let mut b = vec![0u8; max];
    let n = ulib::read_file(path, &mut b)?;
    core::str::from_utf8(&b[..n]).ok().map(String::from)
}

/// CRC-32 (IEEE), para conferir que um arquivo ficou byte a byte igual.
pub fn crc32(d: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in d {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// Linhas de um texto como (texto, termina com \n): a última linha sem \n é diferente da mesma linha com \n
/// (como no diff do Unix, que marca "\\ No newline at end of file").
fn linhas(s: &str) -> Vec<(&str, bool)> {
    s.split_inclusive('\n')
        .map(|l| {
            let nl = l.ends_with('\n');
            let l = l.strip_suffix('\n').unwrap_or(l);
            (l.strip_suffix('\r').unwrap_or(l), nl)
        })
        .collect()
}

/// Operação de uma linha no diff.
#[derive(Clone, Copy, PartialEq)]
enum Op {
    Igual,
    Tira,
    Poe,
}

/// Diff unificado de `a` para `b` (linhas `-`/`+` com `ctx` linhas de contexto, cabeçalhos `---`/`+++` e `@@`).
/// Devolve (texto, linhas acrescentadas, linhas removidas). Erro se o trecho que difere passa de `MAX_LINHAS`.
pub fn unificado(a: &str, b: &str, nome_a: &str, nome_b: &str, ctx: usize) -> Result<(String, usize, usize), String> {
    let la = linhas(a);
    let lb = linhas(b);
    // começo e fim iguais ficam fora da tabela (o caso comum: poucas linhas mudam)
    let mut ini = 0;
    while ini < la.len() && ini < lb.len() && la[ini] == lb[ini] {
        ini += 1;
    }
    let mut fim = 0;
    while fim < la.len() - ini && fim < lb.len() - ini && la[la.len() - 1 - fim] == lb[lb.len() - 1 - fim] {
        fim += 1;
    }
    let (ma, mb) = (&la[ini..la.len() - fim], &lb[ini..lb.len() - fim]);
    if ma.len() > MAX_LINHAS || mb.len() > MAX_LINHAS {
        return Err(format!("diff grande demais ({} x {} linhas diferentes; limite {MAX_LINHAS})", ma.len(), mb.len()));
    }
    // LCS: t[i][j] = tamanho da maior subsequência comum de ma[i..] e mb[j..]
    let (n, m) = (ma.len(), mb.len());
    let w = m + 1;
    let mut t = vec![0u16; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i * w + j] = if ma[i] == mb[j] { t[(i + 1) * w + j + 1] + 1 } else { t[(i + 1) * w + j].max(t[i * w + j + 1]) };
        }
    }
    // sequência completa de operações (com o começo e o fim iguais), como (op, índice em a, índice em b)
    let mut ops: Vec<(Op, usize, usize)> = Vec::with_capacity(la.len() + lb.len());
    for k in 0..ini {
        ops.push((Op::Igual, k, k));
    }
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && ma[i] == mb[j] {
            ops.push((Op::Igual, ini + i, ini + j));
            i += 1;
            j += 1;
        } else if i < n && (j == m || t[(i + 1) * w + j] >= t[i * w + j + 1]) {
            // removidas antes das acrescentadas, como no diff do Unix e no git
            ops.push((Op::Tira, ini + i, ini + j));
            i += 1;
        } else {
            ops.push((Op::Poe, ini + i, ini + j));
            j += 1;
        }
    }
    for k in 0..fim {
        ops.push((Op::Igual, la.len() - fim + k, lb.len() - fim + k));
    }
    let (mut mais, mut menos) = (0, 0);
    let mut out = String::new();
    let _ = writeln!(out, "--- {nome_a}");
    let _ = writeln!(out, "+++ {nome_b}");
    // blocos (hunks): cada mudança com até `ctx` linhas iguais em volta; mudanças próximas se juntam
    let mut k = 0;
    while k < ops.len() {
        if ops[k].0 == Op::Igual {
            k += 1;
            continue;
        }
        let ini_h = k.saturating_sub(ctx);
        let mut fim_h = k;
        let mut iguais = 0;
        let mut p = k;
        while p < ops.len() {
            if ops[p].0 == Op::Igual {
                iguais += 1;
                if iguais > 2 * ctx {
                    break;
                }
            } else {
                iguais = 0;
                fim_h = p;
            }
            p += 1;
        }
        let fim_h = (fim_h + ctx + 1).min(ops.len());
        let h = &ops[ini_h..fim_h];
        let (sa, sb) = (h[0].1, h[0].2);
        let ca = h.iter().filter(|o| o.0 != Op::Poe).count();
        let cb = h.iter().filter(|o| o.0 != Op::Tira).count();
        // formato do unified diff: linha inicial 1-based (0 se o lado está vazio)
        let _ = writeln!(out, "@@ -{},{} +{},{} @@", if ca == 0 { sa } else { sa + 1 }, ca, if cb == 0 { sb } else { sb + 1 }, cb);
        for o in h {
            let (c, (txt, nl)) = match o.0 {
                Op::Igual => (' ', la[o.1]),
                Op::Tira => {
                    menos += 1;
                    ('-', la[o.1])
                }
                Op::Poe => {
                    mais += 1;
                    ('+', lb[o.2])
                }
            };
            let _ = writeln!(out, "{c}{txt}");
            if !nl {
                out.push_str("\\ No newline at end of file\n");
            }
        }
        k = fim_h;
    }
    if mais == 0 && menos == 0 {
        out.push_str("(sem diferenças)\n");
    }
    Ok((out, mais, menos))
}
