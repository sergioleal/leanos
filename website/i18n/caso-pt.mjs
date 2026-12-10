// Estudo de caso PreSonus Quantum ES 2 (PT). Fonte dos números: docs/AUDIO.md (§12, §15, §22, §25, §26) e out/testes.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
export default {
  ey: 'Estudo de caso',
  title: 'PreSonus Quantum ES 2: ida e volta de @BEST_MS@ (@BEST_RATE@)',
  desc: 'Ida e volta de áudio USB com a PreSonus Quantum ES 2 num Raspberry Pi 500: @BEST_MS@ no melhor caso (@BEST_RATE@@BEST_IND@), números por taxa, trajetória, como foi medido e o que ainda não foi.',
  lead: 'Ida e volta de áudio USB num Pi 500, com uma única interface: o que mudou, os números por taxa de amostragem, como foi medido e o que ficou sem explicação.',
  chart: {
    h: 'Menor ida e volta, mesma interface, em cada sistema',
    unit: 'ms',
    lean: 'InscenityOS, transporte direto, sem cadeia DSP',
    prov: { label: 'InscenityOS, transporte direto, sem cadeia DSP (192 kHz), provisório, 1 rodada', v: 1.036 },
    bars: [
      { label: 'Windows, ASIO', v: 4.00 },
      { label: 'Windows, Universal Control', v: 4.444 },
      { label: 'Linux (Raspberry Pi 5, ALSA)', v: 5.60 },
      { label: 'macOS, driver genérico', v: 6.583 },
    ],
    alt: 'Gráfico de barras horizontais: InscenityOS @BEST_MS@ (@BEST_RATE@) e @BEST48_MS@ (48 kHz), o valor provisório de 1,036 ms (soak de 10 min a 192 kHz, cadeia vazia), Windows com ASIO 4,00 ms, Windows com Universal Control 4,444 ms, Linux (Raspberry Pi 5, ALSA) 5,60 ms e macOS com driver genérico 6,583 ms.',
    caption: 'Mesma interface (PreSonus Quantum ES 2), ida e volta; computadores, configurações e metodologias diferentes; fontes abaixo. InscenityOS: transporte direto, sem cadeia DSP, rig de usuário; melhor valor medido @BEST_MS@ (@BEST_RATE@, guarda @BEST_GUARD@@BEST_IND@) e, a 48 kHz, @BEST48_MS@. O InscenityOS ainda não tem curva por tamanho de buffer com a cadeia ligada. Provisório: 1,036 ms é uma única rodada de soak de 10 min a 192 kHz, cadeia vazia, loopback, ainda não repetida (o menor p50 dos 20 inícios do mesmo pacote foi 1,161 ms); não é latência de cadeia processada nem valor garantido. O round trip do InscenityOS é medido por nós; os demais são valores de terceiros, com métodos diferentes.',
  },
  traj: {
    h: 'A trajetória',
    unit: 'ms',
    bars: [
      { label: 'Original, lead de 2,5 ms', v: 3.98 },
      { label: 'Modo tardio', v: 2.08 },
      { label: 'Sem carga, escalonador corrigido', v: 1.71 },
      { label: 'Sob carga, na thread de áudio', v: 1.56 },
      { label: 'Rig de usuário, melhor valor atual (@BEST_RATE@, guarda @BEST_GUARD@)', best: true, hl: true },
    ],
    alt: 'Barras: 3,98 ms no início, 2,08 ms com modo tardio, 1,71 ms sem carga, 1,56 ms sob carga e @BEST_MS@ no melhor valor atual do rig de usuário.',
    note: 'As linhas usam instrumentos, pontos de medida e cargas diferentes: as três primeiras são do laço de usuário no kernel normal, a quarta é dentro da thread de áudio e a última é do rig de usuário, direto p50, cadeia vazia (AUDIO.md, TAXAS_CONSOLIDADO.md).',
  },
  steps: {
    unit: 'ms',
    bars: [
      { label: 'Patamar 1', v: 1.513 },
      { label: 'Patamar 2', v: 1.639, hl: true },
      { label: 'Patamar 3', v: 1.763 },
      { label: 'Patamar 4 (raro)', v: 1.888 },
    ],
    alt: 'Barras dos patamares de ida e volta entre partidas: 1,513, 1,639, 1,763 e 1,888 ms, em passos de 125 microssegundos.',
  },
  rates: {
    h: 'Agora: ida e volta por taxa de amostragem',
    intro: 'Rig de usuário no kernel normal, cadeia vazia (passa-direto, sem DSP), tela desligada. Pi 500 e PreSonus Quantum ES 2 em USB 2.0 high-speed, loopback da saída principal 1 para a entrada 1, bloco de um microquadro USB (125 µs) nas três taxas, p50.',
    h125: 'Guarda de 125 microssegundos: direto, p50',
    h0: 'Guarda zero: direto, p50',
    note0: 'A guarda 0 foi medida com @CLIQUES@ cliques por passo e nenhuma falha: isso é dado medido; dizer que o patamar é reprodutível é hipótese, sustentada pelos pacotes e cliques de cada linha da tabela.',
    t: 'Os números completos',
    th: ['Taxa / bloco', 'Guarda', 'Direto p50 / p99', 'Cadeia vazia p50 / p99', 'Acréscimo p50 / p99', 'Erros / underruns / perdas'],
    hint: 'hipótese',
    cond: 'Valores em µs. Direto: do clique escrito ao primeiro retorno. Cadeia vazia: até o segundo retorno, passando pela captura, por uma cadeia sem DSP e pela saída do rig. Acréscimo: cadeia menos direto. Em cada taxa e guarda, a linha é a do pacote mais recente (@PACOTE_TABELA@); o menor valor medido, do #0175, está no destaque. Varredura da guarda de 1000 µs a 0, @NPASSOS@ passos válidos, todos estáveis, com 0 erros, 0 underruns e 0 perdas. Ainda não há NAM, IR nem ganho medidos neste caminho.',
    teachH: 'O que cada taxa mostra',
    teach: [
      '<b>A taxa maior baixa o piso.</b> Na guarda 0, o direto vai de @G0_LIST@; na guarda de 125 µs, de @G125_LIST@.',
      '<b>O software do rig custa perto de zero.</b> Na guarda 0: cadeia e chamada de escrita até @DEC_CADEIA_MAX@ µs; espera do bloco de @DEC_ESPERA@ µs; software do laço de @DEC_SW@ µs (p50, decomposição do pacote @DEC_PACOTE@).',
      '<b>A maior parte do tempo está no USB e na Quantum.</b> A parcela da escrita até o segundo retorno (fila, USB, hardware e volta) mede @DEC_ESCRITA@ µs em 48, 96 e 192 kHz, de um total de @DEC_TOTAL@ µs (pacote @DEC_PACOTE@).',
      '<b>O bloco é um microquadro de 125 µs nas três taxas</b>, com pacotes de 6–7, 12–13 e 24–25 quadros. Nas três, o p50 da cadeia cai 125 µs a cada passo de guarda (varredura do #0175).',
      '<b>Taxas.</b> O clock da Quantum aceita 44,1, 48, 88,2, 96, 176,4 e 192 kHz; o InscenityOS troca a taxa em tempo de execução e opera até 192 kHz.',
    ],
    caveat: 'Os valores dependem do setup (hardware, cabo, porta, tela desligada). Quantum ES 2 em @BEST_XHCI@, porta @BEST_PORTA@. Pacote do melhor valor: @BEST_PACOTE@.',
    alt: { g125: 'Barras do direto p50 com guarda de 125 µs:', g0: 'Barras do direto p50 com guarda zero:' },
  },
  overview: {
    h: 'Visão geral',
    html: `<p>A PreSonus Quantum ES 2 é uma interface de áudio USB. Aqui ela está ligada a um Raspberry Pi 500 que roda o InscenityOS: a saída principal 1 vai por cabo para a entrada 1, e o que se mede é quanto tempo uma amostra leva para sair e voltar. O melhor valor medido é <b>@BEST_MS@</b> a @BEST_RATE@@BEST_IND@, e <b>@BEST48_MS@</b> a 48 kHz@BEST48_IND@.</p>
<p>Para quem toca, essa ida e volta é o atraso entre o gesto e o som que se ouve ao monitorar pelo computador: quanto menor, mais o som sai junto com a mão. Para quem constrói o sistema, é a medida que diz quanto do atraso vem do software e quanto vem do USB e do hardware da interface. Cada número da página tem pacote e data de origem, e os valores de outros sistemas são só os publicados por terceiros, com fonte.</p>`,
  },
  sections: [
    { h: '1. O problema: a latência de ida e volta', html: `<p>Ao tocar um instrumento e ouvi-lo pelo computador, o som passa por três etapas: entra na interface, é processado pelo computador e volta para a saída da interface. A soma do tempo dessas etapas é a latência de ida e volta. Quanto maior, mais difícil tocar em tempo.</p>
<p>Com a mesma interface, valores publicados por terceiros em outros sistemas vão de 4,00 a 6,583 ms (a seção de contexto, mais abaixo, traz cada fonte). O objetivo do InscenityOS neste caminho é medir quanto o sistema consegue baixar esse tempo e se o áudio continua sem falhas ao fazê-lo: por isso, junto com o tempo, a medida registra erros, underruns (a saída ficou sem dados a tempo) e perdas (amostras que não chegaram).</p>` },
    { h: '2. O equipamento e o setup', html: `<ul class="list">
<li><b>Computador:</b> Raspberry Pi 500, com o InscenityOS no kernel normal, um boot por medida.</li>
<li><b>Interface:</b> PreSonus Quantum ES 2, USB Audio Class 2, USB 2.0 high-speed, no controlador @BEST_XHCI@, porta @BEST_PORTA@. O teclado fica em outro controlador (usb1, xhci1, porta 2).</li>
<li><b>Ligação:</b> loopback, cabo da saída principal 1 para a entrada 1.</li>
<li><b>Tela do rig desligada</b> durante a medida, e uma volta de aquecimento antes de contar.</li></ul>
<p>Como o InscenityOS cuida do áudio neste caminho:</p>
<ul class="list">
<li><b>Núcleo 3 reservado.</b> Só a thread de áudio roda ali; o resto do sistema usa os outros três.</li>
<li><b>Tick desligado nesse núcleo</b> enquanto o modo de baixa latência está ligado.</li>
<li><b>Polling.</b> A thread gira sobre o anel de eventos do xHCI, sem dormir e sem passar pelo escalonador.</li>
<li><b>Pacotes de 125 µs.</b> O lead é de um pacote, um microquadro USB.</li>
<li><b>Escrita alinhada ao microquadro.</b> A saída é escrita logo depois de chegar o pacote de entrada; sem esse alinhamento, o jitter de fase medido é de 116 µs.</li></ul>` },
    { h: '3. O método: como medimos', html: `<p>A medida usa um <b>clique</b> curto escrito na saída. O rig mede o tempo até o clique voltar pela entrada. Há dois pontos de leitura:</p>
<ul class="list">
<li><b>Direto:</b> do clique escrito ao primeiro retorno.</li>
<li><b>Cadeia:</b> do primeiro ao segundo retorno, passando pela captura, por uma <b>cadeia vazia</b> (passa-direto, sem DSP) e pela saída do rig.</li>
<li><b>Acréscimo:</b> cadeia menos direto, clique a clique.</li></ul>
<p><b>p50 e p99.</b> O p50 é o valor do meio: metade dos cliques ficou abaixo dele. O p99 é o valor abaixo do qual ficaram 99% dos cliques; com poucos cliques por passo, o p99 fica praticamente igual ao máximo.</p>
<p><b>Bloco.</b> O áudio anda em blocos de um microquadro USB, 125 µs, nas três taxas: 6, 12 e 24 quadros a 48, 96 e 192 kHz.</p>
<p><b>Guarda.</b> É o tempo de folga que o áudio espera antes de entrar na fila de saída. A <b>varredura</b> começa em 1000 µs e desce em passos de 125 µs até 0, com 4 s e 17 cliques por passo, em cada taxa: @NPASSOS@ passos válidos no total, contando as rodadas fixas de 60 s do #0176 (@CLIQUES_MAX@ cliques por ponto, guardas 0 e 125 µs).</p>
<p><b>Válido, dado e hipótese.</b> Um passo só conta se ficou estável e teve 0 erros, 0 underruns e 0 perdas; medida ausente aparece como N/A, nunca como 0. O número medido é <b>dado</b>. A leitura dele (um patamar reprodutível) é sempre <b>hipótese</b>; cada medida traz o que a sustenta, como os pacotes em que ficou estável e os cliques da rodada.</p>` },
    { h: '4. O caminho até aqui', traj: true, html: `<p>Em ordem, só com o que foi medido e documentado:</p>
<ul class="list">
<li><b>Início.</b> Com lead de 2,5 ms, a ida e volta era de 3,98 ms, medida pelo comando <code>audio lat</code>.</li>
<li><b>Modo tardio.</b> A fila de saída passou a ficar sempre com 32 pacotes de silêncio, e só a guarda é atraso. A mediana foi a 2,08 ms.</li>
<li><b>Escalonador corrigido.</b> Sem carga, 1,71 ms, com o modo tardio estável até a guarda de 125 µs e 0 perdas.</li>
<li><b>Dentro da thread de áudio.</b> Sob carga, 1,56 ms. Essa medida omite o custo de entrada e saída de syscall e o atraso do escalonador do laço de usuário; a diferença para 1,71 ms é de 0,15 ms, cerca de um pacote.</li>
<li><b>Estabilidade.</b> Dois testes de 30 minutos sem perda, erro ou underrun. O reinício do fluxo com carga levava 217 s, porque a thread de áudio e o reinício disputavam a mesma trava; com a trava liberada durante o reinício, passou a 125 ms.</li>
<li><b>A tela dentro do laço de áudio.</b> No rig de usuário, a tela era redesenhada dentro do laço: cada desenho custa cerca de 1,67 ms no Pi e deixa um degrau de 1,1 a 1,2 ms a cada 500 ms. Sem a tela, o direto ficou em 1,73 a 1,83 ms (pacote #0169).</li>
<li><b>A varredura acumulava entrada.</b> Entre um passo e outro o rig ficava parado, e o ajuste seguinte lia de uma vez a captura acumulada, até o teto de 384 quadros (8 ms com blocos de 6). Daí os 9,6 a 10,4 ms dos pacotes #0166 e #0167, que não valem. Corrigido no #0169: a captura é descartada no início de cada passo, fora da medida.</li>
<li><b>Taxas maiores.</b> A 96 kHz no kernel-rig, o transporte direto deu 2,8 a 3,1 ms, com picos de 200 a 300 ms e erros. Por decisão do usuário, o teste de 192 kHz passou para o espaço de usuário, no kernel normal: a taxa troca em tempo de execução, o clock da interface confirma a taxa pedida e os três passos de taxa fecharam com 0 erros e 0 underruns (#0175).</li>
<li><b>O piso baixa com a taxa.</b> Na guarda 0, o direto vai de @G0_LIST@.</li></ul>
<p>Entre uma partida e outra, o patamar muda em <b>passos de 125 µs</b>: de 1513 a 1763 µs, 1888 µs em um caso e 1638 e 1639 µs nos reinícios; dentro de uma partida, o jitter é de 3 a 6 µs por minuto. A causa desses patamares segue sem explicação: dois experimentos para reproduzir o patamar de 1514 µs do primeiro início (reiniciar os endpoints e zerar o anel de eventos) não tiveram efeito.</p>`, steps: true },
    { h: '5. O que o resultado significa', html: `<p>Na guarda 0, a decomposição do pacote @DEC_PACOTE@ (p50) mostra para onde vai o tempo:</p>
<ul class="list">
<li><b>O software do rig custa perto de zero:</b> a cadeia e a chamada de escrita somam até @DEC_CADEIA_MAX@ µs e o software do laço fica em @DEC_SW@ µs. A espera do bloco fica em @DEC_ESPERA@ µs, no máximo um microquadro.</li>
<li><b>O resto é USB e hardware:</b> a parcela da escrita até o segundo retorno (fila, USB, hardware da interface e volta) mede @DEC_ESCRITA@ µs a 48, 96 e 192 kHz, de um total de @DEC_TOTAL@ µs.</li>
<li><b>A guarda é tempo puro na fila de saída:</b> nas três taxas, o p50 da cadeia cai 125 µs a cada passo de guarda.</li></ul>
<p>Para quem toca, o que o resultado mostra é que o software deixou de ser a parte grande do atraso neste caminho. Para quem constrói, os caminhos que a documentação aponta daqui para baixo são menos microquadros entre a escrita e a saída (a guarda já está em 0), uma taxa mais alta e outro aparelho.</p>` },
    { h: '6. Limites e próximos passos', html: `<p>O que este resultado não cobre:</p>
<ul class="list">
<li>É o caso de <b>uma</b> interface, uma porta, um cabo de loopback e uma cadeia vazia.</li>
<li>O valor de destaque (@BEST_MS@, guarda @BEST_GUARD@) é o <b>menor medido</b>, não um valor garantido. A estabilidade se repetiu: 17 cliques por passo na varredura do #0175 e uma rodada fixa de 60 s, com @CLIQUES_MAX@ cliques por ponto, no #0176, sem erro, underrun nem perda. O patamar, porém, muda em passos de 125 µs a cada abertura do fluxo: no mesmo ponto, o direto foi @BEST_VAR@.</li>
<li>Latência com NAM, IR ou ganho neste caminho ainda não foi medida (o DSP entra em etapas), nem a latência analógica externa, nem outras interfaces.</li></ul>
<p>Próximos passos, que ainda não são resultado:</p>
<ul class="list">
<li>Rodadas longas com carga de CPU na guarda 0 (as de 60 s sem carga já foram feitas no #0176).</li>
<li>Bloco de tamanho variável (documentado em <a href="${doc('DSP_BLOCO_VARIAVEL.md')}">DSP_BLOCO_VARIAVEL.md</a>).</li>
<li>Taxas fracionárias: o clock da interface aceita 44,1, 88,2 e 176,4 kHz, que não entram na tabela deste pacote.</li>
<li>DSP no caminho (ganho, NAM, IR), medido a cada etapa.</li></ul>` },
    { h: 'Contexto: valores publicados da mesma interface', ctx: true },
    { h: '7. Como reproduzir e fontes', html: `<p>Hardware: Raspberry Pi 500, PreSonus Quantum ES 2 em USB, cabo da saída principal 1 para a entrada 1. Os resultados valem para esse conjunto. Fontes, em português, no <a href="${GH}">repositório</a>:</p>
<ul class="list">
<li><a href="${doc('resultados_quantum.json')}">resultados_quantum.json</a>: um registro por passo, de onde saem os números desta página (pacote do melhor valor: @BEST_PACOTE@).</li>
<li><a href="${doc('TAXAS_CONSOLIDADO.md')}">TAXAS_CONSOLIDADO.md</a>: a régua, as tabelas por taxa e a decomposição.</li>
<li><a href="${doc('RIG.md')}">RIG.md</a>: o rig de usuário, as correções da tela e da varredura (§13.10) e as taxas altas (§13.11).</li>
<li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: o histórico do kernel, o modo tardio e a estabilidade.</li></ul>` },
  ],
  ctx: {
    intro: 'Números de terceiros para a mesma interface a 48 kHz, só como contexto. Cada fonte usa ferramenta, computador e configuração próprios, e um driver de DAW tem buffer configurável; o InscenityOS não.',
    t1: 'Tabela por tamanho de buffer',
    colHead: ['Buffer dos outros sistemas (amostras)', 'Windows, ASIO', 'Windows, Universal Control 4.3.2.1', 'Linux (Raspberry Pi 5, ALSA)', 'macOS, driver genérico'],
    colSrc: ['RMmedia, dez/2024', 'DAWbench, jan/2025', 'PiPedal, nov/2025', 'Gearspace'],
    leanosRow: 'InscenityOS (sem buffer configurável): @BEST48_MS@ a 48 kHz no melhor caso medido (guarda @BEST48_GUARD@@BEST48_IND@); melhor valor geral @BEST_MS@ (@BEST_RATE@).',
    caption: 'Mesma interface, computadores, configurações e metodologias diferentes; não é comparação controlada. O InscenityOS não tem buffer configurável do jeito que um driver de DAW tem. Em ms, ida e volta a 48 kHz; "xrun" onde a fonte registra falha. A postagem do RMmedia não informa a ferramenta; a do PiPedal usa o <code>pipedal_latency_test</code>. Os valores do DAWbench (RTL calculado pelo utilitário, Windows 10 x64) estão na página 15 do PDF de jan/2025, que não informa a taxa de amostragem. Do macOS (Gearspace) entram só os dois tamanhos cuja fonte foi conferida.',
    t2: 'Latência por tamanho de buffer',
    chartAlt: 'Gráfico de linhas: latência de ida e volta em ms por tamanho de buffer de 16 a 512 amostras para Windows (RMmedia e DAWbench), Linux (Raspberry Pi 5, ALSA) e macOS, com o InscenityOS como linha horizontal no melhor valor medido a 48 kHz.',
    chartCap: 'Eixo horizontal: tamanho do buffer em amostras, espaçamento uniforme entre os pontos publicados. O InscenityOS não tem buffer configurável e aparece como linha horizontal, medido em transporte direto, sem cadeia DSP; ainda não tem curva por tamanho de buffer com a cadeia ligada. Cada curva tem metodologia própria.',
    leg: { win: 'Windows, ASIO (RMmedia)', daw: 'Windows, Universal Control (DAWbench)', pi: 'Linux (Raspberry Pi 5, ALSA; PiPedal)', mac: 'macOS, driver genérico (Gearspace)', leanos: 'InscenityOS (transporte direto, sem cadeia DSP)' },
    t5: 'Quando o buffer menor ainda dá xrun',
    stab: 'Os buffers de 16 a 512 amostras são os dos outros sistemas, configuráveis no driver; não são a configuração do InscenityOS. No Raspberry Pi 5 com ALSA (PiPedal, dado de terceiros, não do InscenityOS), a fonte registra xrun no buffer de 16 amostras; na tabela entra o menor valor estável por buffer. No InscenityOS o bloco é de um microquadro USB, 125 µs (6, 12 e 24 amostras a 48, 96 e 192 kHz), e foram duas execuções de 30 minutos sem perda, erro nem underrun (AUDIO.md).',
  },
};
