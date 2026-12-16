// Numeros da Quantum para o site: LIDOS de docs/resultados_quantum.json (gerado pelo Player a cada analise de pacote).
// Nada de numero de destaque escrito a mao: o melhor valor, as barras por taxa e os tokens dos textos saem daqui.
// Qualquer inconsistencia com o JSON derruba o build (throw).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const FILE = fileURLToPath(new URL('../../docs/resultados_quantum.json', import.meta.url));
const J = JSON.parse(readFileSync(FILE, 'utf8'));
const fail = (m) => { throw new Error(`site-quantum: ${m} (docs/resultados_quantum.json)`); };

if (J.schema !== 1) fail(`schema ${J.schema} nao suportado`);
if (!Array.isArray(J.medidas) || !J.medidas.length) fail('sem registros');
const num = (v) => typeof v === 'number' && Number.isFinite(v);
for (const [i, r] of J.medidas.entries()) {
  for (const k of ['taxa_hz', 'n', 'guarda_us', 'cliques', 'erros', 'underruns', 'perdas']) if (!num(r[k])) fail(`registro ${i}: campo ${k} invalido`);
  if (!r.direto || !num(r.direto.p50)) fail(`registro ${i}: direto.p50 invalido`);
  if (typeof r.estavel !== 'boolean') fail(`registro ${i}: estavel`);
  if (!['confirmado', 'indicio', 'invalido'].includes(r.status)) fail(`registro ${i}: status ${r.status}`);
}

const valido = (r) => r.estavel && r.erros === 0 && r.underruns === 0 && r.perdas === 0 && r.status !== 'invalido';
export const VALIDOS = J.medidas.filter(valido);
if (!VALIDOS.length) fail('nenhum registro valido');
const menor = (xs) => xs.reduce((a, b) => (b.direto.p50 < a.direto.p50 ? b : a));
export const BEST = menor(VALIDOS);
export const best48 = menor(VALIDOS.filter((r) => r.taxa_hz === 48000)) ;

// Por taxa: o pacote mais recente que tenha guarda 125 e guarda 0 validos.
const pk = (r) => parseInt(String(r.pacote).replace(/\D/g, ''), 10) || 0;
export const GUARDS = [125, 0];
const taxas = [...new Set(VALIDOS.map((r) => r.taxa_hz))].sort((a, b) => a - b);
export const RATES = taxas.map((t) => {
  const row = { r: t / 1000, hz: t };
  for (const g of GUARDS) {
    const xs = VALIDOS.filter((r) => r.taxa_hz === t && r.guarda_us === g).sort((a, b) => pk(b) - pk(a));
    row['g' + g] = xs[0] || null;
  }
  return row;
}).filter((x) => x.g125 || x.g0);

export const PACOTE = String(BEST.pacote);
// Provisorio (pedido do usuario via gestora, 2026-12-10): soak de 10 min do #0242 (transport_i/resultado.txt, INFO soak_global): 192 kHz, cadeia vazia,
// n=3001, p50 1036 us, p99 1037, p99,9 1038, max 1041, 0 perdidos/underruns/erros. Uma rodada, nao repetida; nao entra em BEST (que sai do JSON).
export const PROV = { p50: 1036, p99: 1037, n: 3001, pacote: '#0242', taxa_hz: 192000, menor_inicio_us: 1161 };
export const ALL_P50 = VALIDOS.map((r) => r.direto.p50);

const pnum = (p) => '#' + String(pk({ pacote: p })).padStart(4, '0');
const dec = (L) => (L === 'pt' ? ',' : '.');
export const ms = (us, L, d = 3) => (us / 1000).toFixed(d).replace('.', dec(L));
const khz = (hz, L) => `${String(hz / 1000).replace('.', dec(L))} kHz`;
// Regra do usuario (2026-12-04): dado medido e dado; toda leitura vira hipotese. O texto vem do campo `rotulo` do JSON.
export const rot = (r, L) => {
  const t = String(r.rotulo || '');
  if (!t) fail(`registro ${r.id}: sem rotulo`);
  if (L === 'pt') return t.replace('hipotese de patamar reprodutivel', 'hipótese de patamar reprodutível').replace('sustentada por', 'sustentada por').replace('estavel em', 'estável em').replace('pacotes', 'pacotes').replace('nesta rodada', 'nesta rodada');
  return t.replace('hipotese de patamar reprodutivel', 'hypothesis of a reproducible plateau').replace('sustentada por estavel em', 'supported by being stable in').replace('sustentada por', 'supported by').replace('ponto repetido no mesmo pacote', 'a point repeated in the same package').replace(/ pacotes/, ' packages').replace('cliques nesta rodada', 'clicks in this run');
};
const ind = (r, L) => `, ${L === 'pt' ? 'hipótese de patamar reprodutível' : 'hypothesis of a reproducible plateau'}`;
const note = (r, L) => `; ${rot(r, L)}`;
const list = (key, L) => RATES.filter((x) => x[key]).map((x) => `${khz(x.hz, L)} ${ms(x[key].direto.p50, L)} ms`).join(L === 'pt' ? '; ' : '; ');
const listUs = (key, L) => RATES.filter((x) => x[key]).map((x) => `${x[key].direto.p50} µs (${khz(x.hz, L)})`);
// Decomposicao (p50, guarda 0): bloco opcional dos registros; o site exige que exista.
const DEC = VALIDOS.filter((r) => r.decomposicao && r.guarda_us === 0 && r.pacote === BEST.pacote).sort((a, b) => a.taxa_hz - b.taxa_hz);
if (DEC.length < 3) fail('faltam registros de guarda 0 com o bloco decomposicao');
for (const r of DEC) for (const k of ['espera_bloco_us', 'software_laco_us', 'cadeia_escrita_us', 'escrita_ate_2o_retorno_us', 'total_cadeia_us']) if (!num(r.decomposicao[k])) fail(`decomposicao ${r.id}: ${k} invalido`);
const decs = (k) => DEC.map((r) => r.decomposicao[k]);
const faixa = (xs, L) => { const lo = Math.min(...xs), hi = Math.max(...xs); return lo === hi ? String(lo) : `${lo} ${L === 'pt' ? 'a' : 'to'} ${hi}`; };
const junta = (xs, L) => (xs.length < 2 ? xs.join('') : xs.slice(0, -1).join(', ') + (L === 'pt' ? ' e ' : ' and ') + xs[xs.length - 1]);
export const DEC_NUMS = DEC.flatMap((r) => Object.values(r.decomposicao)).map(String);
const g0 = RATES.filter((x) => x.g0);
const clq0 = g0.length ? Math.min(...g0.map((x) => x.g0.cliques)) : 0;
const PTAB = Math.max(...RATES.flatMap((x) => [x.g125, x.g0]).filter(Boolean).map(pk));
// Mesmo ponto (taxa e guarda do destaque) em cada pacote em que foi medido valido, do mais antigo ao mais novo.
const MESMO = VALIDOS.filter((r) => r.taxa_hz === BEST.taxa_hz && r.guarda_us === BEST.guarda_us).sort((a, b) => pk(a) - pk(b));
const CLQ_MAX = Math.max(...VALIDOS.map((r) => r.cliques));

// Tokens @X@ dos textos (por idioma).
export function tokens(L) {
  const lst = (key) => { const a = listUs(key, L); return a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + (L === 'pt' ? ' e ' : ' and ') + a[a.length - 1]; };
  return {
    '@PROV_MS@': `${ms(PROV.p50, L)} ms`,
    '@BEST_MS@': `${ms(BEST.direto.p50, L)} ms`,
    '@BEST_US@': `${BEST.direto.p50} µs`,
    '@BEST_RATE@': khz(BEST.taxa_hz, L),
    '@BEST_GUARD@': String(BEST.guarda_us),
    '@BEST_IND@': ind(BEST, L),
    '@BEST_NOTE@': note(BEST, L),
    '@BEST_ROTULO@': rot(BEST, L),
    '@BEST_PACOTE@': pnum(BEST.pacote),
    '@BEST48_MS@': `${ms(best48.direto.p50, L)} ms`,
    '@BEST48_GUARD@': String(best48.guarda_us),
    '@BEST48_IND@': ind(best48, L),
    '@RATES125@': list('g125', L),
    '@G125_LIST@': lst('g125'),
    '@G0_LIST@': lst('g0'),
    '@CLIQUES@': String(clq0),
    '@CLIQUES_MAX@': String(CLQ_MAX),
    '@PACOTE_TABELA@': pnum(PTAB),
    '@BEST_VAR@': junta(MESMO.map((r) => `${r.direto.p50} µs (${pnum(r.pacote)}, ${r.cliques} ${L === 'pt' ? 'cliques' : 'clicks'})`), L),
    '@NPASSOS@': String(VALIDOS.length),
    '@DEC_ESPERA@': faixa(decs('espera_bloco_us'), L),
    '@DEC_SW@': faixa(decs('software_laco_us'), L),
    '@DEC_CADEIA_MAX@': String(Math.max(...decs('cadeia_escrita_us'))),
    '@DEC_ESCRITA@': junta(decs('escrita_ate_2o_retorno_us'), L),
    '@DEC_TOTAL@': junta(decs('total_cadeia_us'), L),
    '@DEC_PACOTE@': pnum(DEC[0].pacote),
    '@BEST_XHCI@': String(BEST.xhci || ''),
    '@BEST_PORTA@': String(BEST.porta ?? ''),
  };
}

// Aplica os tokens em todas as strings de um objeto (profundo, no lugar).
export function inject(obj, L) {
  const T = tokens(L);
  const re = /@[A-Z0-9_]+@/g;
  const fix = (s) => s.replace(re, (t) => { if (!(t in T)) fail(`token desconhecido ${t}`); return T[t]; });
  const walk = (o) => {
    if (Array.isArray(o)) { o.forEach((v, i) => { if (typeof v === 'string') o[i] = fix(v); else if (v && typeof v === 'object') walk(v); }); }
    else if (o && typeof o === 'object') { for (const k of Object.keys(o)) { const v = o[k]; if (typeof v === 'string') o[k] = fix(v); else if (v && typeof v === 'object') walk(v); } }
  };
  walk(obj);
  return obj;
}
