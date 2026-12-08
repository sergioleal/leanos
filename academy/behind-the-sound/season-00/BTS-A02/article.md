# O que é o som e como ele vira um sinal elétrico?

> Como a vibração de uma corda ou da sua voz chega aos circuitos de áudio?

<!-- BTS-A02; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Toque a mesma nota em uma guitarra e cante essa nota. A altura pode ser semelhante, mas você reconhece imediatamente qual é a voz e qual é o instrumento. Para entender essa diferença e sua captura, precisamos separar **vibração**, **som no ar** e **sinal elétrico**.

No [mapa do rig](../BTS-A01/article.md#figura-1--mapa-mestre-analógico), estamos na origem do sinal, antes dos cabos, pedais e amplificadores.

## Entenda a nota pelo movimento

Imagine dois balanços: um completa mais idas e voltas no mesmo tempo; outro se desloca mais longe a cada movimento. O primeiro ajuda a imaginar frequência, ligada à altura da nota; o segundo, amplitude, ligada à magnitude da vibração. Não são a mesma mudança.

Se os balanços completam ciclos juntos, mas chegam às extremidades em momentos diferentes, temos uma imagem para sua relação de fase. Ela exige uma referência entre os movimentos. A analogia trata de oscilações: o ar não é um conjunto de balanços viajando até o ouvido, e dobrar o deslocamento não significa dobrar o volume percebido.

Para o músico, a consequência é direta: tocar mais forte não é o mesmo que tocar mais agudo. E tocar a mesma nota em dois instrumentos não garante o mesmo timbre. A forma do movimento e a maneira como ele começa e termina também contam.

```mermaid
flowchart TD
    C["Corda em movimento"] -. "interação magnética" .-> P["Captador magnético"]
    P --> E["Sinal elétrico"]
    V["Voz: som no ar"] -. "pressão acústica" .-> M["Microfone"]
    M --> E
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 1,3 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** as setas tracejadas representam interações mecânicas ou acústicas; as contínuas, saídas elétricas analógicas. O captador magnético não é um microfone colocado debaixo da corda.

## O que é e por que importa

No ar, uma fonte vibrante produz variações de pressão que se propagam. As partículas oscilam localmente; não precisam viajar da caixa até seu ouvido para transmitir a perturbação. Uma representação gráfica pode mostrar pressão em função do tempo em um ponto do espaço. Isso é uma **forma de onda**, não o desenho da trajetória das partículas. [R1](#r1)

Na saída elétrica de um transdutor, podemos representar tensão em função do tempo. Os eixos mudam de grandeza e unidade: pressão em pascals, tensão em volts. A forma elétrica carrega informação sobre a vibração, dentro da resposta e dos limites do dispositivo.

## Como funciona

### Frequência, amplitude e fase

**Frequência** é o número de ciclos por segundo, medido em hertz, ou Hz. Uma oscilação de 440 Hz repete seu ciclo 440 vezes em um segundo. O tempo de cada ciclo é chamado de período; a conta aparece no aprofundamento opcional. Frequência ajuda a explicar a altura percebida, mas sons complexos exigem considerar várias componentes.

**Amplitude** descreve a magnitude da variação. Maior amplitude de pressão, em condições comparáveis, corresponde a maior nível de pressão sonora. A sensação de volume também depende da frequência, da duração e da audição; amplitude e volume percebido não são sinônimos.

**Fase** descreve a posição no ciclo em relação a uma referência. Ao somar dois sinais, a relação de fase afeta o resultado. Só dizer que um sinal “tem fase” não informa se existe cancelamento: é preciso dizer em relação a quê, em qual frequência e como os sinais se combinam. [R2](#r2)

### Fundamental e harmônicos

Uma senoide ideal tem uma única frequência. Uma nota musical pode reunir uma fundamental e componentes em múltiplos inteiros dela, os **harmônicos**. As intensidades dessas componentes e sua evolução no tempo participam do timbre. Nem toda componente de um som real precisa ser harmônica, e o ataque também ajuda a reconhecer a fonte. [R3](#r3)

Tocar “a mesma nota” não significa produzir a mesma forma de onda. Essa é uma razão para a guitarra e a voz continuarem distintas mesmo afinadas na mesma altura.

### Captador e microfone

Um captador magnético utiliza a interação entre cordas ferromagnéticas, campo magnético e bobinas. O movimento altera o fluxo magnético associado à bobina e produz tensão. Sua posição e construção participam da resposta. Outros instrumentos podem usar captação piezoelétrica ou microfones; são mecanismos diferentes. [R4](#r4)

No microfone dinâmico de bobina móvel, o som movimenta um diafragma ligado a uma bobina em um campo magnético. No condensador, o movimento do diafragma altera um sistema capacitivo; a eletrônica associada necessita de alimentação apropriada. Ambos são transdutores, com respostas e limites próprios. [R5](#r5)

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

Para uma oscilação periódica, `T = 1/f`. Em 440 Hz, o período é aproximadamente 2,27 ms. A leitura abaixo formaliza as grandezas já apresentadas, sem exigir sua consulta para compreender a nota.

### Exemplo prático: ler uma forma de onda

Considere a tensão **ideal e ilustrativa** `v(t) = 0,1 × sen(2π × 440 × t)`, com `t` em segundos e tensão em volts.

| Instante aproximado | Tensão |
| --- | --- |
| 0 ms | 0 V |
| 0,568 ms | +0,1 V |
| 1,136 ms | 0 V |
| 1,705 ms | −0,1 V |
| 2,273 ms | 0 V |

O pico é 0,1 V e o valor pico a pico é 0,2 V. A tabela destaca posições de uma função contínua para explicar um ciclo; não representa amostragem digital ou uma medição de guitarra. Se a amplitude dobrar, a frequência continua sendo 440 Hz. Se a frequência dobrar, o período cai pela metade.

Uma nota de guitarra, porém, não terá obrigatoriamente essa forma: haverá ataque, decaimento e componentes adicionais. O exemplo isola as grandezas para que possamos reconhecê-las depois.

## Mitos e equívocos comuns

**“O cabo recebe o som que saiu da corda.”** A entrada elétrica recebe a saída do transdutor. A propagação acústica e a representação elétrica são etapas diferentes.

**“Duas ondas invertidas sempre se cancelam.”** O cancelamento completo exige sinais com amplitudes iguais e oposição apropriada quando somados. Com sinais distintos, o resultado costuma ser parcial e dependente da frequência. [R2](#r2)

## O que aprendemos

O som pode ser descrito como variação de pressão; os circuitos trabalham com sua representação elétrica. Frequência, amplitude, fase e conteúdo harmônico respondem a perguntas diferentes. Captadores e microfones fazem a ligação entre o mundo mecânico e o circuito, cada um com seu princípio e sua resposta.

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
