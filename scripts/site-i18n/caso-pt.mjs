// Estudo de caso PreSonus Quantum ES 2 (PT). Fonte dos números: docs/AUDIO.md (§12, §15, §22, §25, §26) e out/testes.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
export default {
  ey: 'Estudo de caso',
  title: 'PreSonus Quantum ES 2: de 3,98 ms a 1,56 ms',
  desc: 'Ida e volta de áudio USB com a PreSonus Quantum ES 2 num Raspberry Pi 500: trajetória, o que fez diferença, como foi medido e o que ainda não foi.',
  lead: 'Ida e volta de áudio USB num Pi 500, com uma única interface: o que mudou, como foi medido e o que ficou sem explicação.',
  chart: {
    h: 'Menor ida e volta a 48 kHz, mesma interface, em cada sistema',
    unit: 'ms',
    bars: [
      { label: 'LeanOS, transporte direto, sem cadeia DSP', v: 1.514, mark: 1.639, markText: 'patamar nos reinícios: 1,639 ms', hl: true },
      { label: 'Windows, ASIO', v: 4.00 },
      { label: 'Windows, Universal Control', v: 4.444 },
      { label: 'Linux (Raspberry Pi 5, ALSA)', v: 5.60 },
      { label: 'macOS, driver genérico', v: 6.583 },
    ],
    alt: 'Gráfico de barras horizontais: LeanOS 1,514 ms (patamar de 1,639 ms nos reinícios), Windows com ASIO 4,00 ms, Windows com Universal Control 4,444 ms, Linux (Raspberry Pi 5, ALSA) 5,60 ms e macOS com driver genérico 6,583 ms.',
    caption: 'Mesma interface (PreSonus Quantum ES 2), 48 kHz, ida e volta; computadores, configurações e metodologias diferentes; fontes abaixo. O valor do LeanOS é de transporte direto, sem cadeia DSP, e o LeanOS ainda não tem curva por tamanho de buffer com a cadeia ligada.',
  },
  traj: {
    h: 'A trajetória',
    unit: 'ms',
    bars: [
      { label: 'Original, lead de 2,5 ms', v: 3.98 },
      { label: 'Modo tardio', v: 2.08 },
      { label: 'Sem carga, escalonador corrigido', v: 1.71 },
      { label: 'Sob carga, na thread de áudio', v: 1.56, hl: true },
    ],
    alt: 'Barras: 3,98 ms no início, 2,08 ms com modo tardio, 1,71 ms sem carga, 1,56 ms sob carga.',
    note: 'As duas últimas linhas usam pontos de medida e cargas diferentes; a diferença de 0,15 ms entre elas não dá para atribuir só ao instrumento.',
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
  sections: [
    { h: 'O problema', html: `<p>Escrever amostras num Raspberry Pi 500, fazê-las passar por uma interface USB Audio Class 2 e lê-las de volta: saída principal 1 ligada à entrada 1, em loopback. O tempo entre escrever e ler é a ida e volta.</p>` },
    { h: 'O que o LeanOS faz neste caminho', html: `<ul class="list">
<li><b>Núcleo 3 reservado.</b> Só a thread de áudio roda ali; o resto do sistema usa os outros três.</li>
<li><b>Tick desligado nesse núcleo</b> enquanto o modo de baixa latência está ligado.</li>
<li><b>Polling.</b> A thread gira sobre o anel de eventos do xHCI, sem dormir e sem passar pelo escalonador.</li>
<li><b>Pacotes de 125 µs.</b> O lead é de um pacote, um microquadro USB.</li>
<li><b>Escrita alinhada ao microquadro.</b> A saída é escrita logo depois de chegar o pacote de entrada; isso sem esse alinhamento, o jitter de fase medido é de 116 µs.</li></ul>` },
    { h: 'Como medimos', html: `<p>Dois instrumentos, no mesmo início do fluxo. O <b>clique alinhado</b>: o kernel escreve um clique curto no microquadro e mede quando ele volta, no núcleo 3. O <b>sinal contínuo</b>: janelas de 600 por minuto, para comparar repetibilidade. O deslocamento entre os dois (153 a 237 µs) muda de início para início e é só reportado.</p>
<p>Resultado: jitter de <b>3 a 6 µs por minuto</b> dentro de uma partida (1 a 3 µs em janelas de 10 s nas rodadas de inícios). Entre partidas o patamar muda em <b>passos de 125 µs</b>: de 1513 a 1763 µs, e 1888 µs em um caso; nos reinícios, 1638 e 1639 µs.</p>`, steps: true },
    { h: 'Estabilidade', html: `<p>Dois testes de <b>30 minutos</b> sem perda, erro ou underrun; P99,9 em 2000 µs, no limite de 2,0 ms e não abaixo.</p>
<p>O reinício do fluxo com carga levava <b>217 s</b>: a thread de áudio e o reinício disputavam a mesma trava, sem fila. Com a trava liberada durante o reinício, passou a <b>125 ms</b> (1 ms no kernel).</p>` },
    { h: 'O que não deu certo e o que não foi medido', html: `<p>Dois experimentos para reproduzir o patamar de 1514 µs do primeiro início não tiveram efeito: reiniciar os endpoints (B) e zerar o anel de eventos (C). A causa dos patamares segue sem explicação.</p>
<p>Não medido: latência com NAM e IR na cadeia (o DSP entra em etapas), outras interfaces e latência analógica externa. Este é o caso de <b>uma</b> interface.</p>` },
    { h: 'Contexto: valores publicados da mesma interface', ctx: true },
    { h: 'Como reproduzir', html: `<p>Hardware: Raspberry Pi 500, PreSonus Quantum ES 2 em USB, cabo da saída principal 1 para a entrada 1. Os planos de teste e os resultados estão em <a href="${doc('AUDIO.md')}">AUDIO.md</a> (documentação em português), com o código no <a href="${GH}">repositório</a>. Os resultados valem para esse conjunto.</p>` },
  ],
  ctx: {
    intro: 'Números de terceiros para a mesma interface a 48 kHz, só como contexto. Cada fonte usa ferramenta, computador e configuração próprios, e um driver de DAW tem buffer configurável; o LeanOS não.',
    t1: 'Tabela por tamanho de buffer',
    colHead: ['Buffer (amostras)', 'Windows, ASIO', 'Windows, Universal Control 4.3.2.1', 'Linux (Raspberry Pi 5, ALSA)', 'macOS, driver genérico'],
    colSrc: ['RMmedia, dez/2024', 'DAWbench, jan/2025', 'PiPedal, nov/2025', 'Gearspace'],
    leanosRow: 'LeanOS (sem buffer configurável): 1,514 ms no melhor caso; patamar de 1,639 ms nos reinícios.',
    caption: 'Mesma interface, computadores, configurações e metodologias diferentes; não é comparação controlada. O LeanOS não tem buffer configurável do jeito que um driver de DAW tem. Em ms, ida e volta a 48 kHz; "xrun" onde a fonte registra falha. A postagem do RMmedia não informa a ferramenta; a do PiPedal usa o <code>pipedal_latency_test</code>. Os valores do DAWbench (RTL calculado pelo utilitário, Windows 10 x64) estão na página 15 do PDF de jan/2025, que não informa a taxa de amostragem. Do macOS (Gearspace) entram só os dois tamanhos cuja fonte foi conferida.',
    t2: 'Latência por tamanho de buffer',
    chartAlt: 'Gráfico de linhas: latência de ida e volta em ms por tamanho de buffer de 16 a 512 amostras para Windows (RMmedia e DAWbench), Linux (Raspberry Pi 5, ALSA) e macOS, com o LeanOS como linha horizontal em 1,5 ms.',
    chartCap: 'Eixo horizontal: tamanho do buffer em amostras, espaçamento uniforme entre os pontos publicados. O LeanOS não tem buffer configurável e aparece como linha horizontal, medido em transporte direto, sem cadeia DSP; ainda não tem curva por tamanho de buffer com a cadeia ligada. Cada curva tem metodologia própria.',
    leg: { win: 'Windows, ASIO (RMmedia)', daw: 'Windows, Universal Control (DAWbench)', pi: 'Linux (Raspberry Pi 5, ALSA; PiPedal)', mac: 'macOS, driver genérico (Gearspace)', leanos: 'LeanOS (transporte direto, sem cadeia DSP)' },
    t5: 'Quando o buffer menor ainda dá xrun',
    stab: 'No Raspberry Pi 5 com ALSA, a fonte registra xrun no buffer de 16 amostras; na tabela entra o menor valor estável por buffer. No LeanOS o lead é fixo, de um pacote de 125 µs, e foram duas execuções de 30 minutos sem perda, erro nem underrun (AUDIO.md).',
  },
};
