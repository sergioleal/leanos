# Do pedalboard analógico ao rig digital

> O que permanece no caminho do som quando pedais e amplificadores passam a ser representados por algoritmos?

<!-- BTS-A12; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Você liga a guitarra a uma pedaleira e escolhe um amplificador no visor. Pelos fones, aparecem distorção, caixa e ambiência, embora não haja um gabinete de guitarra tocando na sala. As funções são familiares. O que mudou foi a maneira de realizá-las.

O sinal ainda entrou por uma conexão elétrica, e os fones ainda precisam mover ar junto aos seus ouvidos. Entre esses dois pontos, parte do trabalho passou a ser feita com números.

## Da entrada elétrica ao processamento

O **ADC**, conversor analógico-digital, produz uma representação numérica do sinal de entrada. O processador faz operações sobre esses dados. Na volta, o **DAC**, conversor digital-analógico, produz o sinal analógico que seguirá para a reprodução. Conversores e filtros têm faixas de operação e respostas próprias. [R1](#r1)

```mermaid
flowchart TD
    I["Instrumento ou microfone"] --> A["Entrada analógica apropriada"]
    A --> C["ADC: analógico para números"]
    C --> P["Processamento digital"]
    P --> D["DAC: números para analógico"]
    D --> F["Amplificação de saída"]
    F --> O["Alto-falante ou fones"]
    O -. "som no ambiente ou no ouvido" .-> S["Escuta"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    classDef digital fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    class C,P,D digital;
    linkStyle 0,1,4,5 stroke:#FF5A00,stroke-width:2px;
    linkStyle 2,3 stroke:#55C8E8,stroke-width:2px;
```

No desenho, laranja indica sinal analógico, ciano indica o trecho digital e a seta tracejada indica som. ADC e DAC fazem a passagem entre as representações. O percurso mostrado é o da escuta através do processamento; outros caminhos de monitoração podem existir.

A conversão envolve observar o sinal em instantes definidos e representá-lo com precisão finita. A **taxa de amostragem** informa quantas amostras são produzidas por segundo, não qual nota você tocou. A **quantização** diz respeito aos valores disponíveis nessa representação. Os dados descrevem o sinal, não apenas os nomes das notas. [R1](#r1)

Na saída, o DAC e os filtros de reconstrução participam da formação do sinal analógico. O som não está condenado a sair em forma de escada, como alguns desenhos sugerem. As condições para representar e reconstruir frequências serão assunto da Temporada 1.

Tudo o que veio antes da conversão continua importando. O captador precisa encontrar uma entrada apropriada, e o nível precisa caber nela. Uma entrada analógica que já recortou o sinal não é recuperada automaticamente por escolher um bom algoritmo.

## O que você reconhece nos blocos

Um drive pode ser construído por operações não lineares sobre os dados. Um equalizador pode usar filtros calculados. Um delay armazena dados e os lê em outros instantes. O músico continua escolhendo essas funções pelo que elas fazem com a execução, embora sua realização tenha mudado. [R1](#r1)

A representação de uma caixa costuma usar uma **IR**, ou resposta ao impulso. Ela pode descrever a contribuição de alto-falante, gabinete e microfone sob determinadas condições. Isso ajuda a entender por que mudar de IR pode alterar tanto o resultado. Uma IR fixa, porém, não reproduz sozinha todo comportamento que varia com a intensidade da execução. [R2](#r2)

No computador, um **plugin** executa uma dessas funções dentro de um programa compatível. A **interface de áudio** faz a conexão com fontes e reprodução e frequentemente reúne pré-amplificadores, ADC e DAC. Numa pedaleira, essas funções podem estar integradas, sem computador externo.

O programa também precisa receber, armazenar e entregar dados a tempo. Pode trabalhar em blocos, com prazos para processá-los. Esse armazenamento, frequentemente chamado de *buffer*, tem outra função que o buffer analógico de [BTS-A05](../BTS-A05/article.md). O nome se repete; o funcionamento é diferente. [R1](#r1)

## O destino muda o timbre

Um preset ouvido pelos fones pode soar diferente quando você leva a pedaleira para um ensaio. Além da sala e do volume, vale olhar para a reprodução escolhida.

Uma caixa amplificada de reprodução ampla pode receber o sinal com representação de gabinete. Já uma potência apropriada ligada a um gabinete de guitarra real volta a colocar aquele alto-falante no caminho físico. Manter uma representação de caixa antes dele combina duas respostas que talvez não fizessem parte da sua intenção. Não há uma regra de preset que sirva a todas essas ligações: confira a saída utilizada, os blocos ativos e o destino.

Uma saída de sinal não substitui um estágio de potência. Para acionar uma caixa passiva, é preciso a amplificação adequada, como vimos em [BTS-A07](../BTS-A07/article.md).

A escuta também depende do percurso de monitoração. Conversão, transporte, blocos e algoritmos podem contribuir para a latência. A monitoração direta pode evitar parte do software, mas os efeitos desse trecho deixam de entrar na escuta direta. O tempo de um bloco não é toda a latência de ida e volta. [R1](#r1) [R3](#r3)

Ao avaliar o resultado, escute o timbre e a resposta ao tocar como questões relacionadas, mas diferentes. Um atraso pequeno não garante que o timbre sirva à música, assim como um timbre de que você gosta não informa o tempo do percurso.

## Para quem quer ir mais fundo

Uma IR descreve completamente um sistema sob hipóteses de **linearidade** e **invariância no tempo**. No modelo linear, somar ou escalar entradas produz a mesma soma ou escala das saídas. No modelo invariante no tempo, o comportamento não depende do instante em que o sinal é aplicado. Uma IR fixa não inclui automaticamente toda saturação ou mudança com o nível de um amplificador e de uma caixa reais. O tema voltará em BTS-048. [R2](#r2)

Também convém separar controle e áudio. Presets, MIDI ou uma CPU não provam que o sinal de áudio seja digital. Há delays BBD com caminho de áudio analógico e controle por CPU. Para identificar a arquitetura, siga o percurso do áudio, não apenas os recursos do painel. [R4](#r4)

## Próximos conteúdos

[Anterior: latência analógica](../BTS-A11/article.md) · [Rever o mapa inicial](../BTS-A01/article.md) · [Temporada 0](../README.md)

**BTS-001 — O fluxo completo de uma gravação**, planejado para a Temporada 1, separará captura, gravação e monitoração, incluindo o caminho direto. O conteúdo ainda não está disponível como artigo nesta entrega.

## Referências

Consulta: **2026-12-08**. Arquiteturas conceituais; sem benchmarks, medições ou comparação de produtos.

### R1

Analog Devices. *Basics of Embedded Audio Processing*, capítulo 5. [PDF](https://www.analog.com/media/en/dsp-documentation/embedded-media-processing/embedded-media-processing-chapter5.pdf), seções de sinais, ADC, DAC, formatos e blocos de processamento. Utilizado para arquitetura; números de produtos antigos não são recomendações atuais.

### R2

Celestion. [IR Overview & Mix Info](https://www.celestionplus.com/ir-overview/), combinação de alto-falante, gabinete e microfone representada pelas IRs. Carnegie Mellon University, *Introduction to Computer Music*, [§9.5 — Linear, time-invariant filters](https://www.cs.cmu.edu/~15322/book/ch09/05.html), convolução e condições de linearidade e invariância no tempo. Não tratamos uma IR como captura de toda não linearidade.

### R3

Analog Devices. [Fundamental Principles Behind the Sigma-Delta ADC Topology: Part 2](https://www.analog.com/en/resources/technical-articles/fundamental-principles-behind-sigma-delta-adc-topology-part2.html), filtros, atraso de grupo e estabelecimento da resposta. Não implica latência universal para conversores de áudio.

### R4

BOSS. [DM-101 — Delay Machine](https://www.boss.info/global/products/dm-101/), distinção entre circuito BBD de áudio analógico e controle por CPU.
