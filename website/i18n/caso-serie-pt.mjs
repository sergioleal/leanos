// Estudo de caso: 4 redes neurais + 4 convoluções de IR em série, uma thread. PT.
// Fonte: pacote #0245 (out/testes/20261210-191858/mt48x96_hist/boot_A, degraus.csv de r48p1proc, r48p2proc, r96p1proc, r96p2proc) e a análise do Lab dessa colheita. Dado medido; leitura = hipótese.
const tb = (head, rows) => `<div class="tbl"><table><thead><tr>${head.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${c}</td>` : `<td><b>${c}</b></td>`)).join('')}</tr>`).join('')}</tbody></table></div>`;
const T1 = tb(['4 cadeias em série (4 NAM + 4 IR)', 'Passada 1', 'Passada 2'], [
  ['Round trip p50, 96 kHz de transporte com a cadeia a 48 kHz', '1624 µs', '1499 µs'],
  ['Round trip p99,9, 96 kHz de transporte com a cadeia a 48 kHz', '1750 µs', '1625 µs'],
  ['Round trip p50, tudo a 48 kHz nativo', '1874 µs', '1750 µs'],
  ['Round trip p99,9, tudo a 48 kHz nativo', '1876 µs', '1875 µs'],
  ['Custo médio por bloco de 125 µs, 96 kHz / 48 kHz', '46,21 µs / 45,73 µs', '46,20 µs / 45,58 µs'],
  ['Blocos acima de 125 µs em 240000, 96 kHz / 48 kHz', '1671 / 16', '1580 / 12'],
  ['Perdas, underruns, erros, integridade', '0, 0, 0, OK', '0, 0, 0, OK'],
]);
export default {
  card: { h: '4 NAM + 4 IR em série, uma thread', n: '1,5 a 1,6 ms', t: 'round trip com saída processada na Quantum (USB), cerca de 46 µs por bloco de 125 µs; cerca de 0,7% de blocos tardios a 96 kHz. Provisório: 1 boot, 2 passadas.', go: 'Leia o estudo de caso' },
  cta: 'Estudo de caso: 4 NAM + 4 IR em série',
  charts: { chains: { n1: '1 NAM', n2: '2 cadeias em série', n4: '4 cadeias em série' }, a: '48 kHz nativo', b: '96 kHz, cadeia a 48 kHz', unit: 'µs', p: 'passada', late: 'blocos', budget: 'do bloco de 125 µs',
    h1: 'Round trip p50 por número de cadeias em série',
    f1: 'Resultados preliminares: 1 boot, 2 passadas, 147 cliques por passada; saída processada, p50 em passos de 125 µs (resolução do relógio de cliques). Cada passada é mostrada à parte, sem média: o valor depende do degrau de 125 µs do USB sorteado a cada início de fluxo. Barras desde zero.',
    h2: 'Custo médio por bloco contra o prazo de 125 µs', f2: 'Custo médio em µs por bloco de 125 µs (48 kHz: bloco de 6 quadros; 96 kHz: bloco de 12 quadros). A barra cheia é o prazo do bloco, 125 µs; à direita, a fração do prazo a 96 kHz. 1 boot; barras desde zero.',
    h3: 'Blocos tardios (acima de 125 µs) com 4 cadeias em série', f3: 'Em 240000 blocos por passada; 1 boot. A 48 kHz, cerca de 0,006% dos blocos; a 96 kHz, cerca de 0,7%. Sem perdas. A causa não foi investigada.' },
  ey: 'Estudo de caso',
  title: '4 redes neurais e 4 convoluções em série, numa thread: round trip de 1,5 a 1,6 ms',
  desc: 'Quatro NAM e quatro IR em série, numa thread de processamento, com a PreSonus Quantum ES 2: round trip de 1,499 a 1,624 ms, custo de cerca de 46 µs por bloco de 125 µs e cerca de 0,7% de blocos tardios. Medida provisória, 1 boot.',
  lead: 'Quanta cadeia roda dentro de 1,5 a 1,6 ms de round trip? Aqui, quatro redes neurais (NAM) e quatro convoluções de resposta ao impulso (IR) em série, numa thread, e o que isso custa por bloco.',
  sections: [
    { h: 'Resumo: o que foi medido', open: true, html: `<p class="note"><b>Provisório:</b> 1 boot, 2 passadas, 147 cliques por passada, saída processada. Os números são dados medidos; as leituras são hipóteses.</p>
<p>Quatro redes neurais (NAM) e quatro convoluções de IR, em série, executadas numa thread de processamento, deram <b>round trip de 1,499 a 1,624 ms (1,5 a 1,6 ms)</b> na PreSonus Quantum ES 2, com o transporte USB a 96 kHz e a cadeia a 48 kHz (p50 de 1624 µs e 1499 µs nas duas passadas; p99,9 de 1750 µs e 1625 µs). Com tudo a 48 kHz nativo, o p50 foi de 1874 µs e 1750 µs.</p>
<p>O custo médio foi de cerca de <b>46 µs por bloco de 125 µs</b> (cerca de 37% do prazo do bloco). <b>Houve blocos tardios:</b> cerca de 0,7% dos blocos a 96 kHz (1671 e 1580 de 240000) e cerca de 0,006% a 48 kHz (16 e 12). Perdas, underruns e erros: 0, com integridade OK nas duas passadas.</p>
<p>As duas passadas deram valores diferentes (1,499 e 1,624 ms): a diferença é de um degrau de 125 µs do USB, sorteado a cada início de fluxo. Por isso o resultado é uma faixa, e 3 boots foram pedidos para saber como ela se comporta.</p>
{{CH1}}
${T1}` },
    { h: 'O cenário medido', html: `<ul class="list">
<li><b>Processamento:</b> 4 cadeias em série, cada uma com 6 plugins (gate, ganho, NAM, IR, equalizador e delay): <b>4 NAM, 4 IR, 24 plugins</b>, a saída de uma alimentando a seguinte.</li>
<li><b>Uma thread:</b> o processamento roda numa única thread, sem afinidade fixa, nos núcleos 0 a 2 do kernel; o IO USB fica no núcleo 3. O Raspberry Pi 500 tem 4 núcleos Cortex-A76 e esta medida usa uma thread de processamento.</li>
<li><b>Interface:</b> uma interface USB comercial, a PreSonus Quantum ES 2 (enumerada em high-speed, USB 2.0, pelo xHCI do Pi 500), em loopback (saída principal 1 para a entrada 1), modo tardio.</li>
<li><b>Taxa:</b> o transporte USB a 96 kHz com a cadeia a 48 kHz é a configuração desta medida; a comparação entre as taxas está no <a href="@/caso-multitaxa/">estudo de caso da multitaxa</a>.</li>
</ul>` },
    { h: 'Como foi medido', html: `<ul class="list">
<li><b>Round trip por limiar</b> no clique de saída da cadeia, medido na Quantum, com saída <b>processada</b> (a cadeia processa o sinal e a saída leva o resultado). É o round trip até o USB, e não a latência de uma cadeia isolada.</li>
<li><b>p50 por passada,</b> em passos de 125 µs (resolução do relógio de cliques), 147 cliques por passada, 2 passadas, 1 boot.</li>
<li><b>Custo por bloco:</b> custo médio em µs por bloco de 125 µs (a 48 kHz, bloco de 6 quadros; a 96 kHz, bloco de 12 quadros) e blocos tardios (acima de 125 µs) em 240000.</li>
</ul>` },
    { h: 'Custo por bloco e blocos tardios', html: `{{CH2}}{{CH3}}
<p>O custo médio cresce com o número de cadeias: 8,52 µs (1 NAM), 21,24 µs (2 cadeias) e 45,73 µs (4 cadeias) a 48 kHz na passada 1, e 9,31, 21,79 e 46,21 µs a 96 kHz. Com 4 cadeias o p99,9 de custo ficou em 124,8 µs a 48 kHz e 125,5 µs a 96 kHz, perto do prazo de 125 µs, e é aí que aparecem os blocos tardios. <b>Não é "sem tardios":</b> a 96 kHz foram cerca de 0,7% dos blocos. A causa do aumento de 16 e 12 para 1671 e 1580 não foi investigada.</p>` },
    { h: 'Ressalvas', html: `<ul class="list">
<li><b>Provisório:</b> 1 boot e 2 passadas. Foram pedidos 3 boots.</li>
<li><b>Faixa, não valor único:</b> 1,499 e 1,624 ms. O degrau de 125 µs do USB é sorteado a cada início de fluxo, e o valor depende dele. Hipótese; teste: os 3 boots.</li>
<li><b>Blocos tardios existem</b> com 4 cadeias: cerca de 0,7% a 96 kHz.</li>
<li><b>"Uma thread" não é "um núcleo fixado":</b> o processo não está fixado em um núcleo; a thread de processamento roda sem afinidade fixa.</li>
<li><b>Round trip com saída processada medido por clique na Quantum (USB):</b> não é a latência da cadeia isolada, e não afirma que entrada e saída ocorrem no mesmo microquadro.</li>
<li><b>Só valores medidos no InscenityOS;</b> esta página não compara com outros sistemas.</li>
<li>Não mede qualidade sonora.</li>
</ul>` },
    { h: 'Próximos passos', html: `<p>O que ainda não foi usado nesta medida, sem prazo nem ganho prometido:</p>
<ul class="list">
<li>paralelismo entre núcleos (hoje, uma thread de processamento);</li>
<li>otimizações específicas do DSP;</li>
<li>GPIO e I2S com a Codec Zero;</li>
<li>transporte Ethernet L2 próprio.</li>
</ul>
<p class="note">Fonte: pacote #0245 (1 boot, 2 passadas; degraus.csv de cada passada) e a análise do Lab dessa colheita. Medidas do InscenityOS num Raspberry Pi 500 com a PreSonus Quantum ES 2.</p>` },
  ],
};
