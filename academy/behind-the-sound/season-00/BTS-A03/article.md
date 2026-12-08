# O que realmente viaja pelo cabo do instrumento?

> Por que trocar o comprimento do cabo pode mudar os agudos de uma guitarra?

<!-- BTS-A03; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você troca o cabo curto por um mais longo e percebe que a palhetada perdeu um pouco do brilho. A guitarra continua igual, o amplificador também, e nenhum botão mudou. Como um cabo sem controle algum conseguiu alterar o timbre?

O cabo parece um simples caminho, mas participa do que a guitarra consegue entregar ao amplificador. Ele trabalha junto com o captador de um lado e a entrada do outro. Numa guitarra passiva, trocar esse caminho pode mudar o brilho antes de você tocar em qualquer controle de tonalidade. [R3](#r3)

## O cabo leva um sinal, não o som pelo ar

Como vimos em [BTS-A02](../BTS-A02/article.md), o captador produz uma tensão que varia com a vibração da corda. É essa variação elétrica que segue pelo cabo. O som volta a existir no ar quando um alto-falante transforma o sinal em movimento.

No cabo de instrumento, um condutor leva o sinal e outro faz parte do retorno da ligação. Entre eles existe um isolante. Eles não precisam se tocar para interagir eletricamente: podem acumular cargas opostas, que mudam conforme a tensão varia. Essa propriedade recebe o nome de **capacitância**.

Quando o sinal muda, a distribuição dessas cargas também precisa mudar. Essa movimentação é a **corrente elétrica**. Quanto mais depressa a tensão precisa variar, mais essa parte da ligação pode exigir do captador. E ele tem limites: é uma bobina real, com resistência e outras propriedades, não uma fonte capaz de sustentar o mesmo sinal diante de qualquer exigência. [R1](#r1) [R3](#r3)

É aí que o cabo pode mudar o timbre. Os agudos correspondem a variações mais rápidas; a interação elétrica pode alterar sua intensidade em relação aos graves. Não é necessário haver um defeito ou um fio partido para isso acontecer.

## Por que o mesmo cabo não faz a mesma coisa em toda guitarra?

A bobina do captador também entra nessa história. Em conjunto com as capacitâncias e as perdas da ligação, ela pode destacar uma região de frequências. Esse destaque é uma **ressonância**. Se o cabo muda, a região de destaque pode mudar junto: a guitarra pode ficar mais fechada, mais brilhante ou com outra ênfase no timbre. [R3](#r3)

Por isso, resumir o cabo a uma quantidade fixa de agudos perdida por metro seria enganoso. Mais comprimento costuma significar mais capacitância, mas cabos de mesmo comprimento podem ter valores diferentes. Além disso, captador, controles e entrada continuam participando da resposta. Até baixar o volume da guitarra pode mudar a interação.

Uma guitarra com eletrônica ativa oferece outra condição ao cabo. Depois de um circuito de saída apropriado, o sinal pode sofrer uma mudança bem menor com o mesmo comprimento. O nome ou o preço do cabo, sozinho, não prevê o que você vai ouvir em todas essas ligações.

## O que um buffer muda nessa ligação

Imagine a guitarra passiva ligada diretamente a um cabo longo. O próprio captador precisa alimentar aquela ligação. Agora coloque, antes desse trecho longo, um circuito que receba o sinal exigindo pouca corrente do captador e use sua alimentação para entregar o sinal à etapa seguinte. Essa é a função de um **buffer analógico**. [R4](#r4)

A mudança importante não precisa ser de volume. O buffer pode receber uma variação pequena e entregar praticamente a mesma variação, agora usando sua própria alimentação para atender o trecho seguinte. O captador deixa de fazer sozinho esse trabalho. A guitarra continua dando a forma do sinal; o circuito assume a tarefa de alimentá-lo no cabo posterior.

Você verá essa diferença descrita como **impedância**. Neste caminho, uma entrada de impedância alta exige pouca corrente da guitarra. Na saída do buffer, impedância baixa ajuda a manter a tensão enquanto o circuito entrega corrente ao cabo e à entrada seguinte. Os dois números contam como as etapas se relacionam; não são uma nota de qualidade em que o maior sempre vence. [R2](#r2)

O trecho antes do buffer ainda está ligado ao captador. Se o cabo longo estiver entre guitarra e buffer, colocar o circuito no fim não desfaz automaticamente a alteração que já aconteceu.

O estado dos pedais também importa. Num pedal em **true bypass**, o circuito de efeito sai do caminho quando ele é desligado, conforme o projeto. Os cabos, porém, continuam conectados entre si. Num bypass com buffer, um circuito eletrônico permanece recebendo e entregando o sinal. É por isso que uma cadeia de pedais desligados não equivale necessariamente a ligar a guitarra ao amplificador por um único cabo curto. [R4](#r4)

Para comparar dois cabos, mantenha guitarra, volume do instrumento, entrada e estado dos pedais. Se você mudar tudo junto, uma diferença real pode aparecer, mas não será possível atribuí-la apenas ao cabo.

## Para quem quer ir mais fundo

Aprofundando a mesma ideia: para manter determinada tensão, quanta corrente a ligação pede? A relação é descrita pela impedância, em ohms. Em áudio, a resposta pode mudar conforme a frequência. Por isso, uma ligação pode exigir pouco do captador nos graves e comportar-se de outro modo nos agudos. Volts medem a tensão; amperes, a corrente.

A **resistência** está associada à dissipação de energia. A **indutância** da bobina está ligada à energia armazenada em seu campo magnético e à resposta às mudanças de corrente. Com as capacitâncias, essas propriedades ajudam a explicar por que o conjunto não responde igualmente a todas as frequências. [R1](#r1)

### Figura 2 — O modelo elétrico simplificado

```mermaid
flowchart TD
    F["Fonte do captador"] --> Z["Bobina: R e L"]
    Z --> N["Saída"]
    N --> C["Capacitâncias"]
    N --> E["Controles e entrada"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** R representa a resistência da bobina; L, sua indutância. As capacitâncias, os controles e a entrada estão ligados à saída e a um retorno comum omitido no desenho. A capacitância do cabo fica entre condutor e retorno, não em série como um componente inserido no fio. O desenho não é uma instrução de montagem.

Podemos estudar uma parte dessa interação num modelo ainda mais simples: uma fonte ideal alimenta, através de uma resistência `R`, uma capacitância `C` ligada ao retorno. Observamos a tensão sobre a capacitância e supomos que a entrada seguinte exija corrente desprezível. Esse é um filtro passa-baixas RC: preserva melhor as frequências baixas e reduz progressivamente as altas.

Sua frequência de corte é `fc = 1 / (2πRC)`. Com `R = 20 kΩ` e `C = 500 pF`, o valor calculado é aproximadamente 15,9 kHz. Ao dobrar C para 1.000 pF, o corte cai para 7,96 kHz. Na frequência de corte, a amplitude fica em cerca de 0,707 do valor em baixa frequência, ou −3 dB. [R3](#r3)

A conta isola o efeito de R e C. Ela não prevê sozinha o som de uma guitarra, porque deixa de fora a indutância do captador e parte da ligação real. Os números são ilustrativos, não medições de cabos.

Em ligações de sinal, usar uma entrada com impedância bem maior que a de saída costuma reduzir a influência da entrada sobre a fonte. Não transfira essa regra para a saída de potência de um amplificador: a conexão com alto-falantes tem outros requisitos, discutidos em [BTS-A08](../BTS-A08/article.md). [R2](#r2)

## Próximos conteúdos

[Anterior: som e sinal](../BTS-A02/article.md) · [Próximo: ganho e níveis](../BTS-A04/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Modelo RC e números calculados pela Academy; sem ensaio de cabos.

### R1

Rod Elliott. [Magnetic Pickups for Guitar and Bass](https://sound-au.com/articles/pickups.htm), §2, circuito equivalente. Resistência, indutância, capacitância e ressonância do captador.

### R2

Dennis Bohn / Rane. *Audio Specifications*, RaneNote 145, 2000. [PDF](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seção “Input & Output Impedance”. Interligação de sinal com impedância de entrada elevada em relação à saída.

### R3

Rod Elliott. *Project 214: Zero Capacitance Guitar Lead*. Maio de 2021. [Documento](https://sound-au.com/project214.htm), introdução. Interação de capacitância do cabo, captador e controles; o projeto eletrônico não é uma atividade proposta ao leitor.

### R4

Paul White / Roland. [The truth about true bypass and buffered guitar pedals](https://www.roland.com/uk/blog/the-truth-about-true-bypass-and-buffered-guitar-pedals/), discussão sobre bypass e baixa impedância de saída. Não adotamos a ideia de que um buffer resolve sozinho toda compatibilidade de nível.
