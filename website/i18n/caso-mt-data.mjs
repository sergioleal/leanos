// Dados do estudo de caso multitaxa, lidos do relatório do Lab da colheita #0245 (lab/data/derived/colheitas/20261210-191858/report.md), 1 boot.
// Round trip em µs, saída processada, média por clique, [passada 1, passada 2]. null = passada com falha de integridade (fora da conta).
export const RT = [
  { k: 'd0', a: [1718, 1787], b: [1803, 1776] },
  { k: 'fn', a: [1879, 1966], b: [1732, 1746] },
  { k: 'fni1', a: [1871, 1870], b: [null, 1684] },
  { k: 'fni4', a: [1972, 1951], b: [1777, 1837] },
  { k: 'fl1', a: [2075, 1910], b: [1873, 1770] },
  { k: 'fs2', a: [1792, 1718], b: [1431, 1467] },
  { k: 'fs4', a: [1822, 1795], b: [1581, 1467] },
];
// Custo médio por bloco de 125 µs (µs), passada 1, e diferença do relatório (média das passadas).
export const COST = [
  { k: 'fn', a: 8.52, b: 9.31, d: '+0,8' },
  { k: 'fni1', a: 9.68, b: 10.47, d: '+0,8 a +0,95' },
  { k: 'fni4', a: 10.31, b: 11.16, d: '+0,8' },
  { k: 'fl1', a: 10.27, b: 11.07, d: '+0,7 a +1,0' },
  { k: 'fs2', a: 21.24, b: 21.79, d: '+0,55' },
  { k: 'fs4', a: 45.6, b: 46.2, d: '+0,5' },
];
// Blocos acima de 125 µs em 240000, 4 cadeias em série: [passada 1, passada 2].
export const LATE = { a: [16, 12], b: [1671, 1580] };
