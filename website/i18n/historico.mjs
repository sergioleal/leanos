// Historico de atualizacoes por pagina (mais recente primeiro). Acrescentar uma linha a cada dado novo.
export const HIST = {
  taxa: {
    pt: [['11/12/2026', 'Primeira versão: pacote #0247 (3 boots, 168 execuções): a cadeia vazia ganha em média 300 µs ao passar o transporte USB para 96 kHz, e as cadeias com NAM e IR ganham menos.']],
    en: [['11 Dec 2026', 'First version: package #0247 (3 boots, 168 runs): the empty chain gains 300 µs on average when the USB transport moves to 96 kHz, and the chains with NAM and IR gain less.']],
  },
  quantum: {
    pt: [['10/12/2026', 'Acrescentado o 1,036 ms (soak de 10 min a 192 kHz, cadeia vazia, n = 3001, 1 rodada, pacote #0242) ao gráfico e ao destaque, junto do 1,241 ms reproduzido.']],
    en: [['10 Dec 2026', 'Added the 1.036 ms (10-minute soak at 192 kHz, empty chain, n = 3001, 1 run, package #0242) to the chart and the highlight, next to the reproduced 1.241 ms.']],
  },
  multitaxa: {
    pt: [['11/12/2026', '3 boots (pacote #0247, 168 execuções): a conclusão mudou. A cadeia vazia ganha em média 300 µs a 96 kHz, e as cadeias com NAM e IR ganham menos (117 a 247 µs); o ganho vem do transporte, e o atraso do reamostrador segue sem prova. Título, texto, gráficos e tabelas reescritos.'],
      ['10/12/2026', 'Primeira versão: pacote #0245, 1 boot, 2 passadas, 147 cliques por célula. Os 3 boots do pacote #0246 serão acrescentados quando chegarem.']],
    en: [['11 Dec 2026', '3 boots (package #0247, 168 runs): the conclusion changed. The empty chain gains 300 µs on average at 96 kHz, and the chains with NAM and IR gain less (117 to 247 µs); the gain comes from the transport, and the resampler delay is still unproven. Title, text, charts and tables rewritten.'],
      ['10 Dec 2026', 'First version: package #0245, 1 boot, 2 passes, 147 clicks per cell. The 3 boots of package #0246 will be added when they arrive.']],
  },
  serie: {
    pt: [['11/12/2026', '3 boots (pacote #0247) somados à primeira medida (#0245): round trip p50 de 1499 a 1749 µs em 8 passadas, então o título passa de 1,5 a 1,6 ms para 1,5 a 1,75 ms. Acrescentados o p99,9 do custo por bloco (125,2 a 127,2 µs a 96 kHz, rente ao prazo) e os blocos tardios por boot (até 1,7% a 96 kHz).'],
      ['10/12/2026', 'Primeira versão: pacote #0245, 1 boot, 2 passadas, 147 cliques por passada (1,499 e 1,624 ms). Mais boots serão acrescentados quando chegarem.']],
    en: [['11 Dec 2026', '3 boots (package #0247) added to the first measurement (#0245): round trip p50 from 1499 to 1749 µs over 8 passes, so the title goes from 1.5 to 1.6 ms to 1.5 to 1.75 ms. Added the cost p99.9 per block (125.2 to 127.2 µs at 96 kHz, right at the deadline) and the late blocks per boot (up to 1.7% at 96 kHz).'],
      ['10 Dec 2026', 'First version: package #0245, 1 boot, 2 passes, 147 clicks per pass (1.499 and 1.624 ms). More boots will be added when they arrive.']],
  },
};
export const histHtml = (k, code) => {
  const H = HIST[k][code]; const T = code === 'pt' ? ['Atualizado em', 'Histórico de atualizações', 'Data', 'O que mudou'] : ['Updated on', 'Update history', 'Date', 'What changed'];
  return { upd: `${T[0]} ${H[0][0]}`, h: T[1], html: `<div class="tbl"><table><thead><tr><th>${T[2]}</th><th>${T[3]}</th></tr></thead><tbody>${H.map(([d, t]) => `<tr><td><b>${d}</b></td><td>${t}</td></tr>`).join('')}</tbody></table></div>` };
};
