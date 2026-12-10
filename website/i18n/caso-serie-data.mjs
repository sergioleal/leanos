// Dados do estudo "4 NAM + 4 IR em série, uma thread". Fonte: out/testes/20261210-191858/mt48x96_hist/boot_A/{r48p1proc,r48p2proc,r96p1proc,r96p2proc}/degraus.csv
// (colunas p50_us, custo_medio_us, blocos_tardios; linhas FN, FS2X1, FS4X1) e o relatório do Lab da colheita #0245. 1 boot, 2 passadas, 147 cliques por passada, saída processada.
// Round trip p50 (µs, resolução 125 µs), [passada 1, passada 2]: a = 48 kHz nativo, b = 96 kHz com a cadeia a 48 kHz.
export const SRT = [
  { k: 'n1', a: [1875, 1999], b: [1750, 1750] },
  { k: 'n2', a: [1750, 1749], b: [1375, 1499] },
  { k: 'n4', a: [1874, 1750], b: [1624, 1499] },
];
// Custo médio por bloco de 125 µs (µs): a = 48 kHz (bloco de 6 quadros), b = 96 kHz (bloco de 12 quadros). p = passada (só onde mostramos as duas).
export const SCOST = [
  { k: 'n1', a: 8.52, b: 9.31, p: 1 },
  { k: 'n2', a: 21.24, b: 21.79, p: 1 },
  { k: 'n4', a: 45.73, b: 46.21, p: 1 },
  { k: 'n4', a: 45.58, b: 46.20, p: 2 },
];
// Blocos acima de 125 µs em 240000, 4 cadeias em série: [passada 1, passada 2].
export const SLATE = { a: [16, 12], b: [1671, 1580] };
