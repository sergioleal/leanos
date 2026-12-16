# O que é o som e como ele vira um sinal elétrico?

> Como a vibração de uma corda ou da sua voz chega aos circuitos de áudio?

<!-- BTS-A02; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Peça a alguém para cantar a nota que você acabou de tocar na guitarra. Mesmo se a afinação coincidir, dificilmente você confundirá as duas fontes de olhos fechados. A voz pode começar macia; a palheta, com um ataque seco. Uma nota pode soar aveludada, a outra brilhante. Chamamos de **timbre** essa identidade que continua diferente quando a nota é a mesma.

## A corda vibra; o ar também

Depois da palhetada, a corda vai e volta muitas vezes por segundo. Essa rapidez da vibração está ligada à nota que ouvimos: uma vibração mais rápida corresponde a um som mais agudo; uma mais lenta, a um som mais grave. A contagem dessas repetições recebe o nome de **frequência**. Quando dizemos 440 hertz, ou 440 Hz, estamos dizendo que são 440 ciclos em um segundo. [R2](#r2)

Tocar com mais força é outra mudança. Em geral, a corda se afasta mais da posição de repouso: aumenta a **amplitude** de seu movimento. Ela pode continuar fazendo a mesma nota, agora com outro ataque e outra intensidade. É a diferença que você já conhece entre tocar um lá com leveza e acentuar esse mesmo lá. A sensação de volume, porém, também depende da frequência, da duração e da nossa audição; não basta dobrar a amplitude para garantir um som percebido como duas vezes mais alto.

Para o som chegar ao ouvido, o movimento precisa se propagar pelo ar. O ar sofre pequenas compressões e expansões, que passam de uma região para a seguinte. As partículas se movem perto de onde já estavam; não são lançadas da caixa até o ouvinte. O que chega é a variação de pressão. [R1](#r1)

Quando você vê uma onda desenhada na tela, imagine um observador parado num ponto, anotando as mudanças que chegam ali. A linha sobe e desce conforme a pressão aumenta e diminui. Ela conta uma história no tempo; não mostra o ar fazendo curvas até o ouvido.

## Por que a mesma nota pode soar tão diferente?

A corda não precisa escolher entre um único movimento simples e outro. Ela pode vibrar de forma mais complexa, reunindo movimentos que se somam. É por isso que a mesma nota pode carregar um som cheio de brilho sem deixar de ser reconhecida como aquela nota.

Num exemplo simples, um lá de 110 Hz pode vir acompanhado de vibrações a 220 Hz, 330 Hz, 440 Hz e assim por diante. A primeira estabelece a base dessa sequência e é chamada de **fundamental**. As que repetem duas, três, quatro vezes sua frequência são os **harmônicos**. Em vez de ouvir cada uma como uma nota separada, normalmente reconhecemos o conjunto como o som daquela corda. [R3](#r3)

Essas vibrações não aparecem todas com a mesma força. É parecido com ouvir a mesma combinação de vozes, mas dar mais destaque a algumas: o conjunto muda de cor. Na guitarra, trocar o ponto da palhetada ou o captador muda a presença dessas partes do som. O lá continua sendo um lá, agora mais brilhante ou mais fechado.

O som também muda enquanto a nota acontece. A palhetada tem um começo marcado; depois, a corda vai perdendo energia. Uma voz começa e sustenta a nota de outra maneira. O timbre inclui essa evolução, não apenas a combinação de frequências num instante.

Nem todo som segue a sequência exata do exemplo. O ruído da palheta, o sopro de uma voz e outras vibrações do instrumento também entram no que ouvimos. A sequência dos harmônicos explica uma parte importante do som musical, sem pretender descrever tudo o que um instrumento produz. [R3](#r3)

## Como a vibração vira eletricidade

O captador magnético tem ímãs e uma bobina de fio. Quando a corda de material apropriado se move nesse campo magnético, a interação produz uma **tensão elétrica** na bobina. Tensão é uma diferença elétrica entre dois pontos, medida em volts. No caso do captador, ela varia acompanhando a vibração da corda. Essa variação é o sinal de áudio que segue pelo cabo. [R4](#r4)

O captador, portanto, não precisa ouvir a guitarra pelo ar. É diferente do microfone, que recebe as variações de pressão do som. Num microfone dinâmico de bobina móvel, elas fazem uma membrana fina — o diafragma — se mover junto com uma bobina num campo magnético, produzindo o sinal elétrico. [R5](#r5)

Num microfone condensador, o movimento dessa membrana altera uma propriedade elétrica do conjunto. A eletrônica transforma a mudança em sinal utilizável e precisa de alimentação apropriada. O princípio muda, mas a tarefa continua sendo transformar uma vibração em algo que os circuitos possam receber. [R5](#r5)

```mermaid
flowchart TD
    C["Corda em movimento"] -. "interação magnética" .-> P["Captador magnético"]
    P --> E["Sinal elétrico"]
    V["Voz: som no ar"] -. "pressão acústica" .-> M["Microfone"]
    M --> E
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 1,3 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** a guitarra pode gerar sinal pela interação da corda com o captador; a voz chega ao microfone pelo ar. As setas contínuas começam nas saídas elétricas. São duas entradas possíveis para o [caminho do áudio](../BTS-A01/article.md#figura-1--mapa-mestre-analógico).

Se desenharmos a tensão de saída ao longo do tempo, teremos uma **forma de onda**. É uma maneira de observar o sinal: quanto a tensão sobe, quanto desce e como varia durante a nota. O desenho já se refere à eletricidade no circuito, não ao deslocamento da corda nem ao ar. O captador e o microfone têm respostas próprias, por isso o sinal guarda uma representação do som dentro dos limites de cada dispositivo.

## Para quem quer ir mais fundo

Para estudar uma mudança de cada vez, podemos deixar a guitarra de lado e usar um sinal de teste muito simples. Seu desenho sobe, desce e repete a mesma curva suave: é uma **senoide**. Ela tem uma única frequência. Como não traz toda a riqueza de uma corda, permite enxergar com facilidade o que muda quando aumentamos a intensidade ou aceleramos a repetição.

O tempo necessário para completar uma volta dessa oscilação é o **período**. A relação é `T = 1/f`. Com 440 ciclos por segundo, cada ciclo dura aproximadamente 2,27 ms.

A função `v(t) = 0,1 × sen(2π × 440 × t)` descreve uma tensão desse tipo, com tempo em segundos e tensão em volts. O número 440 fixa a frequência; 0,1 fixa o pico da tensão. Em um ciclo, alguns valores são:

| Instante aproximado | Tensão |
| --- | --- |
| 0 ms | 0 V |
| 0,568 ms | +0,1 V |
| 1,136 ms | 0 V |
| 1,705 ms | −0,1 V |
| 2,273 ms | 0 V |

O pico é 0,1 V; entre o extremo positivo e o negativo há 0,2 V, o valor pico a pico. Dobrar o pico torna a variação maior sem mudar seus 440 ciclos por segundo. Dobrar a frequência faz os ciclos acontecerem em metade do tempo. A tabela mostra pontos escolhidos de uma função contínua: não é medição de guitarra nem exemplo de amostragem digital.

Ao somar sinais, importa ainda como suas oscilações se encontram. Se duas senoides iguais sobem e descem juntas, a soma tem mais amplitude. Se uma estiver positiva exatamente quando a outra estiver igualmente negativa, podem se cancelar. Essa posição relativa é uma relação de **fase**. A soma só desaparece por completo quando amplitudes e oposição coincidem; inverter um sinal não apaga qualquer outro som. [R2](#r2)

## Próximos conteúdos

[Anterior: o caminho do som](../BTS-A01/article.md) · [Próximo: o sinal no cabo](../BTS-A03/article.md) · [Temporada 0](../README.md)

## Referências

Consulta das fontes: **2026-12-08**. Cálculo e tabela próprios; sem medições nesta entrega.

### R1

OpenStax. *University Physics, Volume 1*, §17.1, [Sound Waves](https://openstax.org/books/university-physics-volume-1/pages/17-1-sound-waves). Base para propagação e pressão acústica.

### R2

OpenStax. *Introduction to Behavioral Neuroscience*, §7.1, [Acoustic Cues and Signals](https://openstax.org/books/introduction-behavioral-neuroscience/pages/7-1-acoustic-cues-and-signals). Frequência, amplitude e fase; não equiparamos amplitude física à sensação de volume.

### R3

OpenStax. *Physics*, §14.4, [Sound Interference and Resonance](https://openstax.org/books/physics/pages/14-4-sound-interference-and-resonance). Fundamental, harmônicos e superposição.

### R4

Rod Elliott. *Magnetic Pickups for Guitar and Bass*. Setembro de 2025. [Documento](https://sound-au.com/articles/pickups.htm), introdução e circuito equivalente. Mecanismo magnético e influência elétrica da construção.

### R5

Shure. [Mic Basics: Transducers, Polar Patterns, & Frequency Response](https://www.shure.com/en-US/insights/microphone-basics-transducers-polar-patterns-frequency-response), seções sobre transdutores dinâmicos e condensadores.
