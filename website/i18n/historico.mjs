// Historico de atualizacoes por pagina (mais recente primeiro). Acrescentar uma linha a cada dado novo.
export const HIST = {
  quantum: {
    pt: [['10/12/2026', 'Acrescentado o 1,036 ms (soak de 10 min a 192 kHz, cadeia vazia, n = 3001, 1 rodada, pacote #0242) ao gráfico e ao destaque, junto do 1,241 ms reproduzido.']],
    en: [['10 Dec 2026', 'Added the 1.036 ms (10-minute soak at 192 kHz, empty chain, n = 3001, 1 run, package #0242) to the chart and the highlight, next to the reproduced 1.241 ms.']],
  },
  multitaxa: {
    pt: [['10/12/2026', 'Primeira versão: pacote #0245, 1 boot, 2 passadas, 147 cliques por célula. Os 3 boots do pacote #0246 serão acrescentados quando chegarem.']],
    en: [['10 Dec 2026', 'First version: package #0245, 1 boot, 2 passes, 147 clicks per cell. The 3 boots of package #0246 will be added when they arrive.']],
  },
  serie: {
    pt: [['10/12/2026', 'Primeira versão: pacote #0245, 1 boot, 2 passadas, 147 cliques por passada (1,499 e 1,624 ms). Mais boots serão acrescentados quando chegarem.']],
    en: [['10 Dec 2026', 'First version: package #0245, 1 boot, 2 passes, 147 clicks per pass (1.499 and 1.624 ms). More boots will be added when they arrive.']],
  },
};
export const histHtml = (k, code) => {
  const H = HIST[k][code]; const T = code === 'pt' ? ['Atualizado em', 'Histórico de atualizações', 'Data', 'O que mudou'] : ['Updated on', 'Update history', 'Date', 'What changed'];
  return { upd: `${T[0]} ${H[0][0]}`, h: T[1], html: `<div class="tbl"><table><thead><tr><th>${T[2]}</th><th>${T[3]}</th></tr></thead><tbody>${H.map(([d, t]) => `<tr><td><b>${d}</b></td><td>${t}</td></tr>`).join('')}</tbody></table></div>` };
};
