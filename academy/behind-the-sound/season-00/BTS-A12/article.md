# Do pedalboard analógico ao rig digital

> O que permanece no caminho do som quando pedais e amplificadores passam a ser representados por algoritmos?

<!-- BTS-A12; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você liga a guitarra a uma pedaleira, escolhe um amplificador no visor e toca pelos fones. O som tem drive, caráter de caixa e reverberação, embora nenhum gabinete de guitarra esteja tocando na sala.

Parte das funções que você conhece passou a ser feita por cálculos. Mas a guitarra ainda entregou um sinal elétrico, e os fones ainda precisam movimentar ar para você ouvir. O mundo físico continua nas duas pontas do sistema.

## Como o sinal entra nos cálculos

A saída da guitarra não é uma lista de números. É uma tensão que varia com a execução. Para processá-la digitalmente, um circuito observa essa tensão em instantes definidos e produz valores numéricos que a representam. Esse circuito é o **ADC**, conversor analógico-digital. [R1](#r1)

Cada observação produz uma **amostra**. Uma taxa de 48 kHz significa 48 mil amostras por segundo. Não quer dizer que a nota tocada tenha 48 mil vibrações por segundo: a taxa informa quantas vezes o sinal é observado, não qual nota você fez.

Esses valores têm uma precisão disponível, como uma régua tem marcas de medida. Se o que você quer anotar fica entre duas marcas, precisa escolher como representá-lo com o detalhe que a régua oferece. No conversor, essa escolha faz parte da **quantização**: a amplitude é expressa pelos valores disponíveis. A sequência acompanha o sinal que você tocou; ela não é uma partitura com o nome da nota. [R1](#r1)

O processador usa esses dados para realizar as funções escolhidas. Na saída, outro circuito, o **DAC**, conversor digital-analógico, usa os valores para produzir novamente um sinal analógico. A eletrônica de saída, incluindo os filtros de reconstrução, participa dessa formação. O sinal final não precisa ter os degraus que aparecem em alguns desenhos simplificados. [R1](#r1)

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

**Esquema conceitual:** laranja indica os trechos analógicos e ciano, o digital. ADC e DAC fazem a passagem entre as representações. A última seta é som chegando ao ouvido. O desenho mostra escuta através do processamento; outros caminhos de monitoração podem existir.

A entrada continua precisando ser adequada ao instrumento. Se ela já distorcer de uma maneira indesejada antes da conversão, os cálculos recebem uma representação dessa distorção. Escolher um bom efeito depois não recupera automaticamente a forma que foi perdida.

## O drive mudou de lugar, não de função musical

Num drive analógico, o circuito muda a forma da tensão. Num drive digital, os cálculos mudam os valores que representam essa tensão. O músico continua ouvindo como a transformação responde às notas e à palhetada.

Um equalizador pode calcular a mudança de intensidade de cada faixa. Um delay guarda dados para reproduzi-los mais tarde. O modo de realizar o efeito mudou, mas a diferença entre colocar o delay antes ou depois do drive continua fazendo sentido. Os blocos ainda recebem o resultado uns dos outros. [R1](#r1)

No computador, você pode acrescentar um drive ou um equalizador ao programa carregando um **plugin**. Ele é o componente de software que realiza aquela função dentro de um host compatível. A **interface de áudio** cuida da ligação com o instrumento e a escuta, frequentemente reunindo pré, ADC e DAC. Numa pedaleira, funções semelhantes podem estar na mesma caixa, sem exigir um computador externo.

Para manter o som contínuo, o computador pode preparar grupos de amostras e guardar resultados prontos enquanto a saída usa o grupo anterior. A memória desse percurso é o **buffer**. Pense num pequeno estoque de áudio que precisa ser reposto a tempo. Aqui, a palavra ganhou outra função: o buffer analógico ajudava a alimentar a ligação elétrica; o digital armazena dados. [R1](#r1)

## Por que o preset dos fones muda quando vai para uma caixa?

Uma parte importante do preset pode ser a representação de um gabinete com microfone. Ela costuma usar uma **IR**, ou resposta ao impulso: dados que descrevem como uma combinação modifica o sinal. O processamento aplica essa resposta à guitarra para reproduzir características daquela captura. Trocar a IR pode, portanto, mudar o caráter da caixa e da microfonação representadas, mesmo sem trocar o modelo de amplificador. [R2](#r2)

Nos fones, você ouve essa representação através da resposta dos próprios fones. Numa caixa amplificada de reprodução ampla, é a caixa e o ambiente que reproduzem o resultado. Já ao usar uma potência apropriada e um gabinete real de guitarra, o alto-falante de guitarra volta a participar fisicamente do timbre.

Nesse último caso, manter uma representação de gabinete antes do gabinete real combina duas respostas. Pode ser uma escolha musical, mas não é o mesmo percurso que você ouvia nos fones. Antes de procurar um defeito no preset, confira quais blocos estão ativos e o que está ligado à saída.

A saída precisa também ter a função correta. Uma saída de sinal não move diretamente uma caixa passiva comum: é preciso o estágio de potência adequado, como explicado em [BTS-A07](../BTS-A07/article.md).

## O que você ouve enquanto toca

Os conversores, o transporte dos dados e o processamento levam tempo. Certos efeitos também precisam guardar parte do sinal para realizar sua função. Por isso, o tamanho de um bloco não informa sozinho toda a latência entre tocar e ouvir. [R1](#r1) [R3](#r3)

A **monitoração direta** oferece um caminho que pode evitar parte do software. Ela permite ouvir a entrada por outro percurso, mas não inclui automaticamente os efeitos que estavam naquele trecho evitado. Você pode ganhar uma escuta com menos atraso e deixar de ouvir o drive do plugin, por exemplo.

Esse tempo e o timbre são questões diferentes. Um sistema pode responder rapidamente e não produzir o som que você procura. Também pode ter um timbre interessante, mas um percurso de escuta que atrapalha sua execução. Como em [BTS-A11](../BTS-A11/article.md), a comparação de tempos precisa dizer onde o caminho começa e termina.

## Para quem quer ir mais fundo

A IR pode ser entendida como a resposta que um toque muito breve deixa no sistema. Para aplicá-la à guitarra, o processamento faz cada amostra contribuir com uma resposta desse tipo, ajustada ao valor que chegou; depois soma essas contribuições ao longo do tempo. Essa operação é a **convolução**. Para uma única resposta descrever completamente o sistema, ele precisa obedecer a duas condições: linearidade e invariância no tempo. [R2](#r2)

A primeira condição pede um comportamento proporcional: dobrar a entrada dobra a saída, e duas entradas juntas dão a soma do que produziriam separadas. Se a palhetada mais forte provoca uma nova saturação, a resposta já mudou de outra maneira e essa condição deixa de valer. A segunda pede que o equipamento continue se comportando igual: tocar o mesmo sinal mais tarde deve produzir a mesma resposta, apenas mais tarde.

Uma IR fixa não inclui, portanto, toda mudança de saturação ou de resposta com a intensidade num amplificador e num alto-falante reais. Ela pode representar uma parte muito útil do timbre sem ser um modelo completo de tudo o que acontece naquele equipamento. O assunto voltará em [O que é uma resposta ao impulso (IR)?](../../season-05/BTS-048/article.md). [R2](#r2)

Por fim, controle e caminho de áudio podem usar tecnologias diferentes. MIDI, presets ou uma CPU no painel não provam que o sinal musical seja digital. Há delays BBD com áudio analógico e controle por processador. Para identificar a arquitetura, é preciso saber se o áudio passa por conversão, não apenas se o aparelho guarda regulagens. [R4](#r4)

## Próximos conteúdos

[Anterior: latência analógica](../BTS-A11/article.md) · [Rever o mapa inicial](../BTS-A01/article.md) · [Temporada 0](../README.md)

**[O fluxo completo de uma gravação](../../season-01/BTS-001/article.md)**, na Temporada 1, separa captura, gravação e monitoração, incluindo o caminho direto.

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
