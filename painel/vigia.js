// Vigia da fila de disparos do painel: imprime uma linha para cada proposta que o usuario mandou disparar
// ("na fila"). A sessao gestora le a linha, envia a mensagem a sessao dona e marca a proposta como "enviada".
// Uso: node painel/vigia.js   (somente leitura)
const fs = require('fs'), path = require('path');
const f = path.resolve(__dirname, '..', 'historico', 'propostas.json');
const avisadas = new Set();
setInterval(() => {
  let l = [];
  try { l = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { return; }
  for (const p of l) if (p.status === 'na fila' && !avisadas.has(p.id + p.pedido)) {
    avisadas.add(p.id + p.pedido);
    console.log('DISPARO ' + p.id + ' -> ' + p.sessao + ' (' + p.sessao_id + '): ' + p.titulo);
  }
}, 2000);
console.log('vigia ativo');
