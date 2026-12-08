# Por que a ordem dos pedais muda o som?

> O que muda quando um efeito recebe o instrumento limpo ou o resultado de outro efeito?

<!-- BTS-A06; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Toque uma nota com overdrive e delay, deixando espaço para ouvir as repetições. Com o drive antes, o delay recebe o som já distorcido e o repete. Invertendo a ordem, quem recebe as repetições é o drive. Agora os ecos que ainda estão soando entram junto com a próxima nota na distorção.

A mudança está no que chega a cada entrada. O pedal não sabe que uma parte veio da execução atual e outra é uma repetição: trabalha com a soma que recebeu. [R1](#r1)

```mermaid
flowchart TD
    I1["Instrumento"] --> O1["Overdrive"]
    O1 --> D1["Delay"]
    D1 --> A1["Amplificador: exemplo A"]
    I2["Instrumento"] --> D2["Delay"]
    D2 --> O2["Overdrive"]
    O2 --> A2["Amplificador: exemplo B"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** são duas maneiras alternativas de ligar os mesmos efeitos. A comparação não pressupõe que uma delas seja melhor para toda música.

## Distorcer uma repetição ou repetir uma distorção?

Com o delay depois do drive, as repetições partem do som que já foi transformado. Se o delay não acrescentar sua própria distorção, os ecos podem diminuir de volume conservando bastante daquele caráter inicial.

Com o delay antes, cada repetição volta a entrar no drive. As mais fracas podem distorcer menos; uma repetição somada a uma nota nova pode levar o estágio a distorcer mais. As notas passam a influenciar umas às outras na entrada do efeito. Dependendo do ajuste, você pode gostar dessa mistura ou sentir falta de separação entre os ecos.

É mais fácil perceber essa mistura quando o drive trabalha bastante e os ecos estão presentes. Com pouca distorção ou repetições discretas, a diferença pode ser pequena. A ordem abre possibilidades; a regulagem decide quanto delas você vai ouvir.

## A ordem também muda a dinâmica

Um equalizador antes do drive pode reduzir os graves que entram na distorção. Depois dele, o equalizador encontra um sinal já transformado, incluindo as novas frequências produzidas pelo recorte. Reduzir agudos nesse ponto muda o resultado da distorção, sem mudar o sinal que entrou no drive. [R2](#r2)

O **compressor** pode segurar as partes mais fortes em relação às mais fracas. Antes de um drive, isso muda a distância entre uma palhetada leve e uma forte que chegam à distorção. Depois, o compressor recebe o som já transformado. Seu tempo de reação também importa: deixar passar o ataque ou contê-lo muda a sensação da nota.

Um **gate** atenua o sinal quando ele fica abaixo de um limiar. Depois do delay, as repetições que vão enfraquecendo podem cruzar esse limiar e ser cortadas. Antes dele, o gate pode fechar a entrada enquanto o delay ainda reproduz o que recebeu antes. A diferença aparece justamente na duração das caudas.

Efeitos como chorus, flanger e phaser também mudam o sinal entregue à próxima entrada. Ouvir essa entrada como um som já modificado costuma ser mais útil que tentar decorar uma ordem obrigatória para todos os pedais. [R1](#r1) [R3](#r3)

## Nem todo caminho é uma fila de pedais

Numa ligação **em série**, a saída de um efeito alimenta a entrada do seguinte, como nos desenhos. Num caminho **em paralelo**, o sinal se divide e os resultados voltam a ser somados. Por exemplo, um ramo pode manter a guitarra direta enquanto outro acrescenta apenas as repetições.

A soma exige cuidado. Se os dois ramos também trouxerem o mesmo sinal direto, essa parte pode ficar mais alta. Se uma cópia chegar um pouco depois da outra, certas frequências podem se reforçar e outras se reduzir. Por isso o controle de mistura, ou a opção de saída somente com efeito, pode fazer parte da configuração de um sistema paralelo.

O [loop do amplificador](../BTS-A01/article.md#figura-2--exemplo-de-loop-em-série) oferece outra posição: frequentemente entre pré e potência. Um delay ali recebe o som já transformado pelo pré. Na entrada do amplificador, recebe o instrumento antes do pré, e suas repetições ainda vão passar por ele. Essa é a mesma pergunta sobre ordem, agora incluindo uma parte do amplificador. [R4](#r4)

Loops podem ser em série ou em paralelo. Antes de ligar, confira no manual a função do send e do return e os níveis aceitos. Um pedal que funciona bem na entrada de instrumento não é automaticamente compatível com qualquer loop.

## Para quem quer ir mais fundo

Trocar pedais pode mudar mais que a posição dos efeitos. As entradas e saídas têm impedâncias, e um buffer que passa a ser o primeiro circuito pode mudar a interação entre o captador e os cabos. Mesmo com os efeitos desligados, essa diferença elétrica pode permanecer. É o caso discutido em [BTS-A03](../BTS-A03/article.md).

Uma conta simples permite isolar o efeito da ordem. Suponha uma operação `G(x) = 2x`, que dobra o valor recebido, e outra, `C(x)`, que limita a saída ao intervalo de −1 a +1. Começando com 0,75, dobrar e depois limitar dá `C(2 × 0,75) = 1`. Limitar e depois dobrar dá `2 × C(0,75) = 1,5`.

A entrada foi a mesma e as duas operações também. Só a ordem mudou — e foi suficiente para mudar o resultado. A matemática chama isso de **não comutatividade**. A conta é um exemplo ideal, não uma simulação de pedal, mas torna visível o motivo de “colocar mais ganho” antes do recorte ser diferente de aumentar o resultado depois.

Há operações que permitem a troca sem alterar a resposta combinada. Dois filtros ideais lineares e invariantes no tempo podem ter essa propriedade sob condições apropriadas: escalar ou somar entradas não muda sua regra de resposta, e essa regra permanece a mesma ao longo do tempo. Pedais reais podem acrescentar saturação, ruído e interação entre entradas e saídas; por isso a propriedade matemática não garante que quaisquer dois pedais possam ser invertidos sem diferença.

Ouça também o tipo de movimento que o efeito cria. No tremolo, o nível cresce e diminui. Em chorus e flanger, a mistura pode incluir cópias com atraso que muda; no phaser, a relação de fase é trabalhada para criar reforços e reduções. Um reverb pode sugerir um espaço de reflexões, enquanto o delay deixa as repetições mais reconhecíveis. Cada um oferece ao pedal seguinte um som com outra história, por isso a troca de posição não tem uma única consequência para toda a família. [R1](#r1) [R3](#r3)

## Próximos conteúdos

[Anterior: dentro do pedal](../BTS-A05/article.md) · [Próximo: amplificadores](../BTS-A07/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo numérico próprio, sem comparar produtos ou medir rigs.

### R1

Henry Yates / BOSS. [The Ultimate Guide to Guitar Effects Pedal Order and Signal Chain](https://articles.boss.info/the-ultimate-guide-to-guitar-effects-pedal-order-and-signal-chain/), famílias de efeitos e sequência de processamento. Recomendações musicais da fonte não são tratadas como obrigações.

### R2

Analog Devices. [AN-649](https://www.analog.com/en/resources/app-notes/AN-649.html), funções e respostas de filtros; Rane, [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), distorção e intermodulação. Base para a distinção entre filtragem e não linearidade.

### R3

BOSS. [The Delay Pedal Glossary](https://articles.boss.info/the-delay-pedal-glossary/), conceitos de atraso, repetições e modulação. Não pressupõe que todo delay tenha a mesma arquitetura.

### R4

Lee Glynn / BOSS. [Getting the Most Out of Your Overdrive Pedal](https://articles.boss.info/getting-the-most-out-of-your-overdrive-pedal/), seção “In the FX Loop”. Usado para o ponto funcional de inserção entre pré e potência.
