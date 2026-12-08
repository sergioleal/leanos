# O que acontece dentro de um pedal analógico?

> Como um pequeno circuito pode filtrar, amplificar ou distorcer o sinal do instrumento?

<!-- BTS-A05; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Você aumenta o drive de um pedal e o som muda sob os dedos: o ataque se comprime, aparecem outros harmônicos, a nota parece sustentar de outra maneira. Depois mexe no volume de saída e consegue deixá-la mais baixa sem perder aquele caráter.

Por fora são dois botões. Por dentro, eles podem atuar em lugares diferentes do circuito. Entender essa diferença costuma explicar mais sobre o pedal do que saber o nome de uma peça famosa.

## O sinal muda em mais de um lugar

Um pedal recebe uma tensão que varia com a execução. Seu circuito pode aumentar essa variação, reduzir certas frequências, limitar picos ou combinar sinais. Num pedal analógico, essas transformações acontecem por meio das grandezas elétricas, sem exigir que o áudio seja convertido em números.

```mermaid
flowchart TD
    E["Entrada"] --> C["Acoplamento e adaptação"]
    C --> F["Filtros e estágio de efeito"]
    F --> N["Controle de nível e saída"]
    A["Alimentação"] -. "energia para os estágios ativos" .-> F
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1,2 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** entrada, efeito e saída representam funções que podem estar reunidas ou dispostas de outra forma. A alimentação fornece energia aos estágios ativos e aparece separada do caminho do áudio.

Os filtros ajudam a dar caráter ao efeito. Um **passa-altas** pode reduzir graves; um **passa-baixas**, agudos. Eles podem aparecer antes ou depois do estágio de distorção. A posição importa porque determina o que será distorcido e quais componentes serão reduzidas depois. A resposta de fase e de tempo também faz parte do comportamento do filtro. [R3](#r3)

Quando o ganho aumenta e um estágio deixa de responder proporcionalmente à entrada, a forma do sinal muda. Diodos, transistores e amplificadores podem participar dessa não linearidade. O resultado depende de como estão ligados, dos valores em volta e do sinal recebido. O nome do componente, isoladamente, não informa todo o timbre. [R4](#r4)

Um controle de saída pode reduzir o resultado já processado. Assim, duas regulagens com volume final semelhante ainda podem ter ataques e distorções diferentes. Essa relação entre drive e saída retoma o [ganho e os limites dos estágios](../BTS-A04/article.md).

## O pedal desligado também faz parte da ligação

Em true bypass, o circuito de efeito é retirado do percurso direto conforme a implementação. Os cabos, porém, continuam conectados. Num bypass com buffer, um estágio eletrônico permanece no caminho.

O **buffer analógico** pode receber o sinal com pouco carregamento da fonte e alimentar o trecho seguinte com baixa impedância de saída. Ele pode fazer isso mantendo o ganho de tensão próximo de um. Ou seja: mudar a relação entre fonte e carga não exige aumentar o volume. [R2](#r2)

Isso ajuda a explicar por que uma guitarra passiva pode responder de outra maneira quando um pedal entra na cadeia, mesmo sem o efeito ligado. A influência depende do circuito e da posição do buffer, como vimos no [artigo sobre cabos](../BTS-A03/article.md).

True bypass e bypass com buffer descrevem a ligação nesse estado; não dizem, por si só, como o efeito soa ligado. Também não garantem que o pedal aceite qualquer nível de linha ou saída de potência.

## A fonte precisa combinar com o pedal

Para trabalhar, os estágios ativos usam energia da bateria ou da fonte. Tensão, polaridade, tipo de alimentação e corrente disponível precisam atender ao que o pedal pede. Uma fonte com capacidade maior de corrente não obriga o pedal a consumir todo esse valor. Tensão ou polaridade incorretas, por outro lado, podem danificá-lo. [R5](#r5)

Saídas isoladas podem ajudar em algumas interconexões, mas não resolvem toda forma de ruído. Se um pedal muda o som ou começa a zumbir ao entrar no rig, vale distinguir o efeito desejado, a alimentação e a nova ligação entre equipamentos.

## Para quem quer ir mais fundo

Resistores, capacitores, transistores, diodos e amplificadores operacionais podem realizar diferentes funções no circuito. Eles trabalham juntos: alimentação, carga e valores dos componentes alteram as condições de operação. É por isso que trocar uma peça não permite prever sozinho todo o resultado.

Há ainda uma distinção que o painel pode esconder. Uma linha de atraso **BBD**, de bucket brigade device, transfere valores analógicos entre estágios comandados por um relógio. Ela pode ter áudio analógico mesmo trabalhando em etapas no tempo. Ter clock não significa, por si só, converter o áudio em números. [R1](#r1)

Controles e caminho de áudio também podem usar tecnologias diferentes. Há delay documentado com circuito BBD analógico comandado por uma CPU. Presets ou controle digital não bastam para identificar a tecnologia que processa o som. [R6](#r6)

## Próximos conteúdos

[Anterior: ganho e níveis](../BTS-A04/article.md) · [Próximo: ordem dos pedais](../BTS-A06/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Circuito descrito como exemplo funcional; nenhum esquema de montagem ou medição é proposto.

### R1

BOSS / Lee Glynn. [Comparing Analog and Digital Delay Pedals](https://articles.boss.info/comparing-analog-and-digital-delay-pedals/), discussão de BBD e processamento digital. Usado para distinguir tecnologia da linha de atraso.

### R2

Paul White / Roland. [The truth about true bypass and buffered guitar pedals](https://www.roland.com/uk/blog/the-truth-about-true-bypass-and-buffered-guitar-pedals/), seções sobre bypass e buffer. Compatibilidade de nível deve ser conferida separadamente.

### R3

Hank Zumbahlen / Analog Devices. [AN-649: Using the Analog Devices Active Filter Design Tool](https://www.analog.com/en/resources/app-notes/AN-649.html), tipos de filtros e respostas de frequência e fase.

### R4

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seções de distorção harmônica e intermodulação. A presença de novas componentes não define sozinha a preferência musical.

### R5

Truetone. [FAQ — Voltage, Polarity, and Current](https://www.truetone.com/FAQ/), compatibilidade de tensão, polaridade e consumo. As configurações de um produto não são regra para qualquer fonte.

### R6

BOSS. [DM-101 — Delay Machine](https://www.boss.info/global/products/dm-101/), arquitetura descrita como áudio BBD analógico com controle por CPU. Exemplo de separação entre controle e caminho de áudio, sem recomendação comercial.
