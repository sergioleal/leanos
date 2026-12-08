# Do pedalboard analógico ao rig digital

> O que permanece no caminho do som quando pedais e amplificadores passam a ser representados por algoritmos?

<!-- BTS-A12; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Uma pedaleira, um modelador e um computador com plugins podem executar funções que você reconhece do rig: ganho, equalização, distorção, delay e representação de amplificação ou caixa. A mudança é a forma de realizar parte dessas funções. O instrumento continua precisando entrar no sistema, e o músico continua ouvindo uma reprodução física.

Este artigo encerra o percurso iniciado no [mapa analógico](../BTS-A01/article.md#figura-1--mapa-mestre-analógico). Usaremos os conceitos já construídos para apresentar a conversão digital, sem exigir conhecimento prévio de informática.

## Entenda a troca de representação

Imagine descrever um movimento com medições feitas ao longo do tempo e usar essas informações para comandar outra reprodução. O sistema digital faz essa passagem com sinais elétricos: mede e representa, processa os dados e volta a produzir uma saída analógica.

A correspondência é esta: ADC faz a conversão para dados; o processamento transforma a representação; DAC produz novamente um sinal analógico. Não se registram apenas os nomes das notas como em uma partitura. Tampouco o som reconstruído precisa ser uma escada: filtros e condições de representação participam do resultado.

Para quem toca, as perguntas conhecidas permanecem: a entrada aceita meu instrumento? Onde o ganho é ajustado? Que blocos formam o timbre? Qual saída alimenta minha reprodução? A tecnologia muda a realização de parte do caminho, não elimina seus pontos físicos de entrada e escuta.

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

**Esquema conceitual:** laranja identifica sinal analógico, ciano identifica o trecho digital e tracejado identifica som. ADC e DAC são fronteiras de conversão. Transporte, memória, clocks e software foram agrupados; a Temporada 1 os separará. O desenho mostra monitoração pelo processamento, não todos os caminhos possíveis.

## O que é e por que importa

Um **ADC**, conversor analógico-digital, transforma a entrada em uma representação numérica. Um **DAC**, conversor digital-analógico, produz uma saída analógica a partir de dados digitais. Entre eles, um processador pode realizar operações sobre esses dados. Os conversores e seus filtros têm respostas, faixas de operação e tempos próprios. [R1](#r1)

Isso não dispensa os conceitos anteriores. Impedância continua importando na entrada; ganho e headroom continuam importando antes do ADC; amplificação e transdução continuam necessárias para ouvir. Um algoritmo não corrige automaticamente uma entrada analógica já recortada.

## Como funciona

### O que vira número

A conversão envolve observar o sinal em instantes definidos e representá-lo com precisão finita. A **taxa de amostragem** informa quantas amostras por segundo são produzidas; ela não é a frequência da nota musical. A **quantização** está ligada aos valores disponíveis na representação. [R1](#r1)

Depois, filtros de reconstrução e o comportamento do DAC participam da saída. A imagem de uma escada não deve ser confundida com a forma final inevitável do som. As condições para representar frequências e reconstruí-las serão aprofundadas na Temporada 1.

### O que permanece reconhecível

| Função conhecida | Possível realização no rig digital | Etapas físicas que continuam existindo |
| --- | --- | --- |
| Drive | Operação não linear sobre os dados. | Entrada, conversão e saída. |
| Equalização | Filtros implementados por cálculos. | Resposta da reprodução e ambiente. |
| Delay | Armazenamento e leitura de dados em outros instantes. | Conversores e percurso direto conforme a arquitetura. |
| Amplificador modelado | Modelo de comportamento, com escopo definido. | Potência de reprodução, alto-falante ou fones. |
| Caixa representada por IR | Convolução com uma resposta ao impulso. | Sistema que reproduz essa resposta e condições de escuta. |

Essa tabela não promete que toda implementação tenha o mesmo comportamento. Um modelo pode representar somente parte do sistema, e os parâmetros precisam ser identificados.

Uma **IR**, resposta ao impulso, pode representar como um sistema modifica o sinal. Uma IR fixa não reproduz automaticamente toda mudança que depende da intensidade da execução. A condição técnica desse modelo aparece no aprofundamento. [R2](#r2)

### O que é uma interface e o que é um plugin

Uma **interface de áudio** reúne funções de conexão entre fontes, reprodução e processamento, frequentemente incluindo pré-amplificadores, ADC e DAC. Não é somente um conector. Em uma pedaleira, funções semelhantes podem estar integradas ao produto, sem exigir um computador externo.

Um **plugin** é um componente de software executado dentro de um programa compatível. A função musical de um equalizador pode ser reconhecível, mas o transporte dos dados, a execução e o controle pertencem à arquitetura computacional. Um processador pode trabalhar em blocos; esse agrupamento acrescenta condições de prazo e armazenamento que não são o buffer analógico de [BTS-A05](../BTS-A05/article.md). [R1](#r1)

## Exemplo prático: dois destinos, duas cadeias

Imagine a saída de um modelador alimentando uma caixa amplificada de reprodução ampla, com representação de caixa no processamento. Agora imagine alimentar uma potência apropriada ligada a um gabinete de guitarra real. No segundo caso, o alto-falante de guitarra volta a participar fisicamente do timbre; manter uma representação de caixa antes dele pode produzir uma combinação diferente da pretendida.

Não existe uma regra única de preset para ambos. Identifique a saída utilizada, os blocos ativos e o sistema que reproduz o sinal. Nunca use uma saída de sinal de um modelador como se ela pudesse alimentar diretamente qualquer caixa passiva; é necessário o estágio de potência adequado.

## Latência, qualidade e arquitetura

A latência pode incluir conversão, transporte, blocos de processamento e algoritmos. A monitoração direta pode evitar parte do percurso de software e também deixar de incluir os efeitos que estão nesse percurso. Um tempo calculado para um bloco não é toda a latência de ida e volta. [R1](#r1) [R3](#r3)

Não confunda tempo de resposta com qualidade sonora. Um sistema pode ter um atraso pequeno e um timbre inadequado para o objetivo, ou o contrário. Como vimos em [BTS-A11](../BTS-A11/article.md), é preciso definir começo e fim do caminho antes de comparar números.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### O que uma IR fixa representa

Uma resposta ao impulso, ou **IR**, descreve uma resposta sob hipóteses de linearidade e invariância no tempo. Não captura automaticamente toda saturação ou comportamento dependente do nível de uma caixa e de um amplificador. O tema voltará em BTS-048. [R2](#r2)

Linearidade significa, nesse modelo, que somar ou escalar entradas produz a mesma soma ou escala das saídas. Invariância no tempo significa que o comportamento não muda conforme o instante da aplicação. São condições para usar uma única resposta como descrição completa, não promessas de que todo equipamento real as satisfaz.

## Mitos e equívocos comuns

**“Se há MIDI ou presets, o áudio é digital.”** Pode haver controle digital de um caminho analógico. Há exemplo documentado de delay BBD analógico controlado por CPU. [R4](#r4)

**“Digital elimina a engenharia analógica.”** Os transdutores e as conexões físicas continuam. A entrada precisa receber o sinal correto e a saída precisa acionar uma reprodução apropriada.

## O que aprendemos

O rig digital acrescenta representação numérica e processamento, mas preserva a necessidade de capturar, conectar, estabelecer níveis e reproduzir. Agora podemos seguir o mesmo sinal através de ADC, transporte, software e DAC sem perder de vista as funções conhecidas do músico.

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
