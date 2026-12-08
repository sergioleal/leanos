# O que é o som e como ele vira um sinal elétrico?

> Como a vibração de uma corda ou da sua voz chega aos circuitos de áudio?

<!-- BTS-A02; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Toque uma nota na guitarra e tente cantá-la. Mesmo quando a afinação coincide, ninguém confunde a voz com a corda. Há algo além da altura da nota que permite reconhecer cada som.

A diferença começa no movimento que cada fonte produz. A corda vibra; a voz põe o ar em vibração. Essas variações têm ritmo, intensidade e uma forma que muda durante o ataque e o fim da nota. Quando capturadas, precisam virar um sinal com o qual os equipamentos possam trabalhar.

## O ritmo da vibração

Uma corda que completa mais ciclos no mesmo tempo produz uma oscilação de frequência maior. **Frequência** é essa contagem por segundo, medida em hertz, ou Hz. Uma oscilação de 440 Hz completa 440 ciclos em um segundo. Ela ajuda a explicar a altura que percebemos. [R2](#r2)

A força da execução muda outra característica: a **amplitude**, o tamanho da variação. Tocar mais forte e tocar mais agudo são experiências distintas. A sensação de volume também depende da frequência, da duração e da nossa audição; ela não cresce numa proporção simples com a amplitude.

No ar, o som se propaga por variações de pressão. As partículas oscilam perto de suas posições; não precisam sair da caixa e atravessar a sala até o ouvido. Quando um gráfico mostra uma onda subindo e descendo, ele pode estar representando a pressão ao longo do tempo em um ponto. A linha não é a trajetória das partículas. [R1](#r1)

## A mesma nota, outro timbre

Uma senoide ideal tem uma única frequência. A nota de um instrumento costuma reunir várias componentes. Algumas estão em múltiplos inteiros da fundamental: são os **harmônicos**. Sua intensidade e sua evolução ajudam a formar o timbre. Sons reais também podem conter componentes que não seguem esses múltiplos. [R3](#r3)

O começo da nota faz diferença. O ataque de uma palheta e o de uma sílaba não evoluem da mesma maneira, ainda que depois sustentem uma altura parecida. Por isso não basta dizer qual é a nota para descrever o som.

Ao combinar sinais, entra outra relação: a **fase**, a posição de uma oscilação em relação a uma referência. Duas componentes podem se reforçar ou se reduzir na soma. Cancelamento completo exige as condições certas de amplitude e oposição; inverter um sinal qualquer não faz desaparecer outro sinal diferente. [R2](#r2)

## Como esse movimento chega ao cabo

O captador magnético da guitarra usa a interação entre a corda, o campo magnético e uma bobina para produzir tensão elétrica. A construção e a posição do captador influenciam sua resposta. Ele não é um pequeno microfone ouvindo a corda pelo ar. [R4](#r4)

Já o microfone recebe o som. Num modelo dinâmico de bobina móvel, a pressão movimenta um diafragma ligado a uma bobina em um campo magnético. Num condensador, o movimento altera um sistema capacitivo, acompanhado de eletrônica que precisa da alimentação apropriada. São maneiras diferentes de transformar movimento em sinal. [R5](#r5)

```mermaid
flowchart TD
    C["Corda em movimento"] -. "interação magnética" .-> P["Captador magnético"]
    P --> E["Sinal elétrico"]
    V["Voz: som no ar"] -. "pressão acústica" .-> M["Microfone"]
    M --> E
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 1,3 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** as setas tracejadas indicam a interação mecânica ou acústica; as contínuas mostram as saídas elétricas. O [mapa do rig](../BTS-A01/article.md#figura-1--mapa-mestre-analógico) começa por uma dessas formas de captação.

Na saída do captador ou do microfone, já podemos observar uma tensão que varia com o tempo. Um gráfico dela é uma **forma de onda**. Se o gráfico for acústico, o eixo pode mostrar pressão em pascals; se for elétrico, tensão em volts. A representação carrega informação sobre a fonte, dentro da resposta e dos limites do dispositivo.

## Para quem quer ir mais fundo

O tempo de um ciclo é o período: `T = 1/f`. Para 440 Hz, ele vale aproximadamente 2,27 ms.

Considere a tensão ideal `v(t) = 0,1 × sen(2π × 440 × t)`, com tempo em segundos e tensão em volts. Alguns pontos de um ciclo são:

| Instante aproximado | Tensão |
| --- | --- |
| 0 ms | 0 V |
| 0,568 ms | +0,1 V |
| 1,136 ms | 0 V |
| 1,705 ms | −0,1 V |
| 2,273 ms | 0 V |

O pico é 0,1 V; o valor pico a pico, 0,2 V. Dobrar a amplitude mantém a frequência em 440 Hz. Dobrar a frequência reduz o período à metade. A tabela destaca posições de uma função contínua: não é uma medição de guitarra nem uma amostragem digital.

Uma nota tocada não precisa parecer essa senoide. O ataque, o decaimento e as outras componentes continuam presentes — justamente parte do que permite reconhecer quem está tocando ou cantando.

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
