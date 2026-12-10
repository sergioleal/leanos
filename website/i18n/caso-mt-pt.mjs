// Estudo de caso: multitaxa (48 kHz nativo x 96 kHz com a cadeia a 48 kHz pelo reamostrador do host). PT.
// Fonte: pacote #0245 (out/testes/20261210-191858/mt48x96_hist/boot_A) e a análise do Lab (colheita #0245, report.md). Dado medido; leitura = hipótese.
const tb = (head, rows) => `<div class="tbl"><table><thead><tr>${head.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${c}</td>` : `<td><b>${c}</b></td>`)).join('')}</tr>`).join('')}</tbody></table></div>`;
const T1 = tb(['Cadeia', '48 kHz nativo (passada 1 / 2)', '96 kHz, cadeia a 48 kHz (passada 1 / 2)', '48 kHz menos 96 kHz (média das passadas)'], [
  ['Vazia (sem processamento)', '1718 / 1787 µs', '1803 / 1776 µs', '−37 µs'],
  ['1 NAM', '1879 / 1966 µs', '1732 / 1746 µs', '183 µs'],
  ['NAM + IR (IR de 1115 quadros)', '1871 / 1870 µs', '<b>falha de integridade</b> (113 de 147 cliques; 24318 erros) / 1684 µs', '187 µs (só a passada 2)'],
  ['NAM + IR (IR de 20474 quadros)', '1972 / 1951 µs', '1777 / 1837 µs', '154 µs'],
  ['NAM + IR + 4 LOPS', '2075 / 1910 µs', '1873 / 1770 µs', '171 µs'],
  ['2 cadeias em série', '1792 / 1718 µs', '1431 / 1467 µs', '306 µs'],
  ['4 cadeias em série', '1822 / 1795 µs', '1581 / 1467 µs', '284 µs'],
]);
const T2 = tb(['Cadeia', '48 kHz: custo médio / p99,9 / blocos tardios (passadas 1; 2)', '96 kHz: custo médio / p99,9 / blocos tardios (passadas 1; 2)', 'Diferença na média'], [
  ['1 NAM', '8,52 µs / 29,2 µs / 0; 0', '9,31 a 9,32 µs / 30,0 µs / 0; 0', '+0,8 µs'],
  ['NAM + IR (1115 quadros)', '9,68 µs / 29,2 µs / 0; 0', '10,47 a 10,63 µs / 30,0 a 30,2 µs / 0; 0', '+0,8 a +0,95 µs'],
  ['NAM + IR (20474 quadros)', '10,31 a 10,39 µs / 29,5 a 29,8 µs / 0; 0', '11,16 µs / 30,2 µs / 0; 0', '+0,8 µs'],
  ['NAM + IR + 4 LOPS', '10,27 a 10,35 µs / 29,8 a 30,0 µs / 0; 0', '11,07 a 11,24 µs / 30,8 a 31,0 µs / 0; 0', '+0,7 a +1,0 µs'],
  ['2 cadeias em série', '21,24 a 21,25 µs / 61,0 µs / 0; 0', '21,79 µs / 61,5 µs / 0; 0', '+0,55 µs'],
  ['4 cadeias em série', '45,6 a 45,7 µs / 124,8 µs / 16; 12', '46,2 µs / 125,5 µs / 1671; 1580', '+0,5 µs'],
]);
export default {
  charts: {"chains": {"d0": "Cadeia vazia", "fn": "1 NAM", "fni1": "NAM + IR (1115 quadros)", "fni4": "NAM + IR (20474 quadros)", "fl1": "NAM + IR + 4 LOPS", "fs2": "2 cadeias em série", "fs4": "4 cadeias em série"}, "a": "48 kHz nativo", "b": "96 kHz, cadeia a 48 kHz", "unit": "µs", "h1": "Round trip por cadeia: 48 kHz nativo contra 96 kHz com a cadeia a 48 kHz", "f1": "Resultados preliminares, sujeitos à variação dos patamares USB entre inicializações. Métrica: <b>média por clique</b> do Lab (saída processada), média das 2 passadas; não é o p50, que é quantizado em 125 µs. À direita, a variação do 96 kHz em relação ao 48 kHz (negativo = 96 kHz mais rápido). NAM + IR (1115 quadros): só a passada 2 (a passada 1 a 96 kHz falhou na integridade). 1 boot, 147 cliques por passada; barras desde zero.", "h2": "Custo médio por bloco de 125 µs", "f2": "Passada 1 de 2, em µs por bloco; a diferença à direita é a do relatório (média das 2 passadas). Sem perdas nem underruns. 1 boot; barras desde zero.", "h3": "Blocos tardios (acima de 125 µs) com 4 cadeias em série", "f3": "Em 240000 blocos por passada; 1 boot. A 48 kHz, cerca de 0,006% dos blocos; a 96 kHz, cerca de 0,7%. Sem perdas. A causa não foi investigada.", "p": "passada", "late": "blocos"},
  card: { h: 'Multitaxa: transporte a 96 kHz, cadeia a 48 kHz', n: '154 a 306 µs a menos', t: 'no round trip, em 6 de 6 cadeias, contra tudo a 48 kHz; custo por bloco +0,5 a +0,9 µs. Provisório: 1 boot, 2 passadas; com a cadeia vazia não apareceu ganho.', go: 'Leia o estudo de caso' },
  cta: 'Estudo de caso: multitaxa (provisório)',
  ey: 'Estudo de caso',
  title: 'Multitaxa: 48 kHz nativo contra 96 kHz com a cadeia a 48 kHz',
  desc: 'Round trip e custo por bloco com a cadeia de processamento a 48 kHz nativo e a 96 kHz com a cadeia a 48 kHz pelo reamostrador do host: medida provisória, 1 boot, com as ressalvas.',
  lead: 'Quando o transporte USB roda a 96 kHz e a cadeia continua a 48 kHz, o round trip muda? Aqui estão os números de um boot, o que eles não dizem e o que falta medir.',
  sections: [
    { h: 'Resumo: o que foi medido e o que isso sustenta', open: true, html: `<p class="note"><b>Provisório:</b> 1 boot, 2 passadas por célula, 147 cliques e 240000 blocos por célula e passada. Os números são dados medidos; as leituras abaixo são hipóteses, com o que as sustenta, o que as refutaria e o teste que decide.</p>
<p>Em <b>6 de 6 cadeias</b>, o round trip (saída processada, média por clique) foi menor com o transporte a 96 kHz e a cadeia a 48 kHz do que com tudo a 48 kHz nativo: de <b>154 a 306 µs</b> a menos, na média das duas passadas. Por passada, 11 de 12 pares ficaram em 125 µs ou mais a favor dos 96 kHz (o par que ficou abaixo teve 114 µs). O custo por bloco subiu de <b>+0,5 a +0,9 µs</b> na média ao passar de 48 para 96 kHz, e não houve perdas nem underruns nas células com dados.</p>
<p><b>Hipótese H1 (sobrevive com ressalva):</b> o round trip é menor a 96 kHz com a cadeia a 48 kHz. A ressalva é forte: com a <b>cadeia vazia</b> não apareceu ganho (−37 µs na saída processada), e o mesmo caminho varia de 100 a 360 µs entre corridas, a mesma ordem de grandeza do efeito medido nas cadeias. Por isso foram pedidos 3 boots. Esta página será atualizada quando eles chegarem.</p>
{{CH1}}
${T1}
<p class="note">Round trip em µs, média por clique, saída processada, modo tardio; 147 cliques por passada (exceto onde indicado). A coluna da direita é o valor de 48 kHz menos o de 96 kHz: positivo quer dizer que os 96 kHz foram mais rápidos. A resolução do relógio de cliques é de 125 µs; o desvio por clique ficou entre 36 e 95 µs.</p>` },
    { h: 'O que foi comparado e como', html: `<ul class="list">
<li><b>A, 48 kHz nativo:</b> transporte USB e cadeia a 48 kHz.</li>
<li><b>B, 96 kHz com a cadeia a 48 kHz:</b> o transporte USB roda a 96 kHz e o reamostrador do host (qualidade 2) faz a cadeia rodar a 48 kHz.</li>
<li><b>Equipamento:</b> Raspberry Pi 500 com o InscenityOS, PreSonus Quantum ES 2 (enumerada em high-speed, USB 2.0, pelo xHCI do Pi 500), loopback da saída principal 1 para a entrada 1, modo tardio.</li>
<li><b>Cadeias:</b> vazia; 1 NAM; NAM + IR (duas IRs, de 1115 e de 20474 quadros); NAM + IR + 4 LOPS; 2 e 4 cadeias em série.</li>
<li><b>Medida:</b> round trip por limiar, no clique de saída da cadeia, saída <b>processada</b> (a cadeia processa o sinal e a saída leva o resultado); média por clique; 1 boot, 2 passadas, 147 cliques e 240000 blocos por célula e passada. Os cliques a cada cerca de 200 ms varrem a fase do relógio de 125 µs.</li>
<li><b>Custo por bloco:</b> custo médio e p99,9, em µs por bloco de 125 µs, e blocos tardios (acima de 125 µs) em 240000.</li>
</ul>` },
    { h: 'Custo por bloco e prazo', html: `{{CH2}}{{CH3}}
${T2}
<p class="note">Custo em µs por bloco de 125 µs. Blocos tardios = acima de 125 µs, em 240000 por passada. Erros, underruns e perdas: 0 em todas as células com dados, exceto a falha de integridade indicada na tabela de round trip.</p>
<p>O custo médio sobe menos de 1 µs ao passar de 48 para 96 kHz. A exceção marginal é o p99,9: ficou até 1,2 µs acima (a regra pré-definida era 1 µs) em uma passada. <b>Quatro cadeias em série têm blocos tardios nos dois lados:</b> 12 a 16 a 48 kHz e 1580 a 1671 a 96 kHz (cerca de 0,7% de 240000, contra cerca de 0,006%), com o p99,9 de 125,5 µs a 96 kHz, acima do bloco de 125 µs, e sem perdas. A causa do aumento não foi investigada.</p>` },
    { h: 'Ressalvas: por que isto ainda não é conclusão', html: `<ul class="list">
<li><b>A cadeia vazia não mostrou o ganho.</b> Na saída processada, 48 kHz menos 96 kHz foi −37 µs; no braço de saída original foi cerca de +230 µs. O mesmo caminho varia de 100 a 360 µs entre corridas.</li>
<li><b>Hipótese para essa variação:</b> o início de cada fluxo desloca o patamar do round trip em degraus de 125 µs do USB (um sorteio por início). Sustenta: a variação entre corridas da cadeia vazia tem a mesma ordem de grandeza do efeito. Refutaria: a cadeia vazia repetir o mesmo valor em vários boots. Teste: os 3 boots pedidos.</li>
<li><b>O atraso do reamostrador não está provado.</b> O braço de saída original, que isolaria esse atraso, ficou incompleto (3 de 7 células, e uma delas falhou). Não há número de atraso nesta página.</li>
<li><b>Duas células com falha de integridade,</b> registradas e sem causa explicada: NAM + IR (IR de 1115 quadros) a 96 kHz na passada 1 (113 de 147 cliques, 24318 erros, 0 perdas) e a cadeia vazia a 48 kHz na passada 2 do braço de saída original (27 cliques).</li>
<li><b>Saída processada contra original, e microquadro.</b> A saída processada leva o resultado da cadeia; a saída original leva o sinal original e mede só IO e temporização. Os números aqui não afirmam que entrada e saída ocorrem no mesmo microquadro.</li>
<li><b>Não mede qualidade sonora.</b> A qualidade do reamostrador não foi avaliada.</li>
<li><b>Só valores medidos no InscenityOS.</b> Esta página não compara com outros sistemas.</li>
</ul>` },
    { h: 'Hipóteses, com o que as sustenta e o que as refutaria', html: `<ul class="list">
<li><b>H1, o round trip é menor a 96 kHz com a cadeia a 48 kHz (sobrevive no 1º boot, com ressalva).</b> Sustenta: 6 de 6 cadeias com 154 a 306 µs, e 11 de 12 pares por passada. Refutaria: menos de 125 µs de diferença em 2 ou mais cadeias, ou o sinal mudar entre boots. Teste: 3 boots.</li>
<li><b>H1b, o ganho é maior em 2 e 4 cadeias em série (284 a 306 µs) do que em 1 cadeia (154 a 193 µs).</b> Observado, sem causa. Teste: 3 boots, e as cadeias em série também no braço de saída original.</li>
<li><b>H2, o custo e o prazo quase não mudam (sustenta, com margem pequena).</b> Sustenta: +0,5 a +0,9 µs na média, sem perdas nem underruns. Refutaria: perdas em 1 ou 2 cadeias ou mais de 5% de blocos tardios. Em 4 cadeias em série há cerca de 0,7% a 96 kHz.</li>
<li><b>H3, o reamostrador acrescenta um atraso medível no Pi (sem prova).</b> A estimativa com 2 pontos tem ruído maior que o efeito. Teste: o braço de saída original completo, em 3 boots.</li>
</ul>` },
    { h: 'O que falta medir', html: `<ul class="list">
<li>Repetir em 3 boots (pedidos), para separar o efeito do sorteio de degrau entre corridas.</li>
<li>Completar o braço de saída original, com as cadeias em série também.</li>
<li>Investigar os blocos tardios das 4 cadeias em série e as duas falhas de integridade.</li>
</ul>
<p class="note">Fonte: pacote #0245 (1 boot, 2 passadas) e a análise do Lab dessa colheita. Os números por célula estão no relatório do Lab; as medidas são do InscenityOS num Raspberry Pi 500 com a PreSonus Quantum ES 2.</p>` },
  ],
};
