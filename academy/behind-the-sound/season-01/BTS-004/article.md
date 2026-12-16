# Como funciona um pré-amplificador?

> Por que o ganho antes da conversão faz diferença, mesmo quando o volume pode ser aumentado depois?

<!-- BTS-004; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você grava uma voz muito baixa e depois aumenta a pista na DAW. A voz cresce, mas o sopro que a acompanhava também. Em outra tentativa, aumenta bastante o ganho da interface; a interpretação vem mais forte e algumas sílabas distorcem. O ajuste precisa considerar dois extremos: o ruído e o limite do caminho analógico.

O pré-amplificador trabalha antes de o sinal virar dados. Ele dá ao sinal a amplitude necessária para seguir adiante, deixando espaço para os momentos fortes da execução. A melhor regulagem não é obrigatoriamente aquela que faz o medidor chegar mais perto do topo.

## O que muda antes de virar número

O microfone produz uma tensão que varia com o som. Se ela for pequena para a entrada do conversor, o pré pode aumentá-la. Num exemplo ideal, 1 mV com ganho de cem vezes se torna 100 mV, ou 0,1 V. O ganho não acrescentou uma nova interpretação: ampliou a variação recebida.

Esse circuito também acrescenta seu próprio ruído e tem limites de entrada e saída. Um componente projetado para pré-amplificação de microfone, como o documentado pela Texas Instruments, especifica justamente ganho, ruído e condições de operação. Uma peça dessas não representa sozinha uma interface inteira. [R1](#r1)

```mermaid
flowchart TD
    S["Sinal do microfone ou instrumento"] --> I["Entrada apropriada"]
    I --> G["Ganho analógico"]
    G --> A["ADC"]
    A --> P["Amostras no programa"]
    P --> V["Ganho digital posterior"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    classDef digital fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    class S,I,G analogico;
    class A,P,V digital;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
    linkStyle 3,4 stroke:#55C8E8;
```

**Esquema conceitual:** aumentar depois da conversão é outra operação, em outro ponto. O ADC e o pré têm limites próprios; o desenho não presume um único lugar de clipping em todos os equipamentos.

Se o sinal já ficou recortado no pré ou na entrada do ADC, diminuir a pista na DAW deixa menor um registro já alterado. Para evitar o recorte, o ajuste precisa acontecer antes do limite envolvido. Um controle acionado pelo computador pode, em certos projetos, regular ganho analógico remotamente; a posição do mouse não informa a posição do ganho no circuito.

## Por que microfone, linha e Hi-Z não são a mesma entrada

Uma saída de linha costuma oferecer um sinal maior que o de um microfone, mas os valores dependem da fonte. Selecionar linha pode mudar a atenuação, o ganho e outras condições de entrada. Não significa necessariamente que o aparelho tenha retirado todo circuito analógico do percurso. [R2](#r2)

A seleção **Hi-Z**, de alta impedância, é importante para fontes como uma guitarra passiva. A entrada recebe o sinal exigindo pouca corrente do captador, reduzindo sua influência sobre a resposta do instrumento. Ligar a guitarra numa entrada inadequada pode mudar o equilíbrio dos agudos, não apenas o volume. Essa relação foi construída em [BTS-A03](../../season-00/BTS-A03/article.md).

O conector sozinho não escolhe essas condições por você. Em interfaces com entrada combinada, confira o que o XLR e o plugue realmente acessam e qual modo está selecionado.

## Ganho suficiente, sem perseguir o topo do medidor

Ajustar ouvindo apenas a parte mais fraca pode deixar pouca margem para uma sílaba forte ou uma palhetada acentuada. A folga até o limite é o **headroom**. O ajuste precisa considerar a execução que será capturada, não só o nível de um som de teste.

O ganho antes da conversão também pode dar ao sinal uma vantagem sobre ruídos que serão acrescentados depois. Se a voz atravessa esse trecho muito pequena, o ruído das etapas seguintes pesa mais na comparação. Aumentá-la antes pode melhorar essa relação. Já o sopro que veio junto do microfone sobe com ela: o pré não sabe separar automaticamente a voz daquele acompanhante. A documentação de ruído distingue essas origens. [R3](#r3)

Um **pad** atenua o sinal, frequentemente antes de uma etapa que poderia sobrecarregar. Pode ajudar com fontes fortes se o equipamento oferecer esse recurso. Não recupera uma cápsula de microfone que já distorceu, nem garante resolver um limite situado antes dele.

A alimentação phantom é outra função: fornece energia a dispositivos compatíveis pela conexão de áudio apropriada. Não é ganho, não é uma entrada Hi-Z e não deve ser ligada como tentativa de melhorar qualquer sinal baixo. Confirme a compatibilidade do microfone ou da DI e siga a documentação para conectar e alimentar. Essa alimentação foi distinguida de outras fontes em [BTS-A09](../../season-00/BTS-A09/article.md).

## Para quem quer ir mais fundo

Imagine comparar dois prés só pelo sopro na saída, enquanto um está amplificando muito mais que o outro. O ganho diferente embaralha a comparação. Podemos fazer a conta voltar à entrada, dividindo o ruído pelo ganho usado. Essa forma de referir o resultado ajuda a interpretar o **EIN**, ou ruído equivalente de entrada. Para a comparação continuar justa, ganho, resistência da fonte, banda e ponderação ainda precisam acompanhar o número. [R4](#r4)

Considere uma hipótese de ganho de tensão cem vezes, equivalente a 40 dB. Uma parcela de ruído de 100 µV RMS na saída, ao ser referida à entrada por esse ganho, corresponde a 1 µV RMS. É uma ilustração do cálculo, não uma medição de EIN completa: o teste real precisa separar e definir as contribuições observadas.

A margem também pode ser calculada num modelo. Se uma etapa aceita uma saída de até 1 V de pico, uma entrada de 5 mV com ganho cem pede 0,5 V. Uma entrada de 20 mV pede 2 V e ultrapassa aquele limite ideal. Reduzir o ganho digital depois não muda os 2 V que foram pedidos antes da conversão.

A voz sussurrada bem perto do microfone e um canto forte mais distante não começam com o mesmo sinal. Sensibilidade do microfone e limites do circuito também mudam o ponto de partida. É por isso que copiar a posição do ganho de outra sessão não copia a condição daquela gravação.

## Próximos conteúdos

[Anterior: como funciona uma interface de áudio?](../BTS-003/article.md) · [Próximo: como funcionam os conversores ADC e DAC?](../BTS-005/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Texas Instruments. [INA217 datasheet, Rev. C](https://www.ti.com/lit/ds/symlink/ina217.pdf). Descrição funcional e condições de ganho e ruído. Exemplo de componente, sem proposta de montagem ou transferência de seus valores a uma interface.

### R2

Focusrite. [What are the differences between mic, line, and instrument level?](https://support.focusrite.com/hc/en-gb/articles/115004171025-What-are-the-differences-between-mic-line-and-instrument-level). Funções das entradas e limites de conexão. Níveis de categorias não são tensões universais.

### R3

Analog Devices. [AN-940: Low Noise Amplifier Selection Guide for Optimal Noise Performance](https://www.analog.com/en/resources/app-notes/an-940.html). Ruído da fonte e do amplificador e participação das impedâncias e banda.

### R4

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf). Seções EIN, Maximum Input Level e Maximum Gain. Valores dos exemplos são hipóteses calculadas pela Academy.
