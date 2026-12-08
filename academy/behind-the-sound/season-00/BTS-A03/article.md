# O que realmente viaja pelo cabo do instrumento?

> Por que trocar o comprimento do cabo pode mudar os agudos de uma guitarra?

<!-- BTS-A03; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Você toca com um cabo curto. Troca por um mais longo, mantém a guitarra e o amplificador e percebe que o ataque parece menos brilhante. O que mudou, se o cabo não tem um botão de tonalidade?

O cabo faz parte do circuito que começa no [captador](../BTS-A02/article.md) e termina na entrada do pedal ou amplificador. O resultado depende dos três juntos. A consequência musical é esta: **certas combinações deixam passar um equilíbrio de frequências diferente**.

## O que é e por que importa

O cabo não é um túnel por onde a nota passa intacta. Seus dois condutores, separados por um isolante, também permitem armazenar e devolver pequenas quantidades de energia elétrica. Quando ligados a um captador e a uma entrada reais, participam da resposta do instrumento. Chamamos essa propriedade de **capacitância**. [R3](#r3)

Agudos correspondem a componentes que variam mais rapidamente no tempo. Essa troca de energia pode afetá-las de modo diferente das componentes mais lentas. Em uma guitarra passiva, também pode mudar a região de destaque criada pela interação entre captador e conexão. Por isso o efeito pode ser mudança de brilho ou de uma ênfase do timbre, e não apenas uma perda uniforme de volume. [R1](#r1)

## Modelo mental: uma bolsa elástica ligada a uma tubulação

Imagine uma bomba que faz a pressão subir e descer, ligada a um tubo com uma pequena bolsa elástica em uma derivação. Parte do movimento vai expandir e contrair a bolsa. Ela pode devolver o que recebeu; não é um vazamento que leva tudo embora.

Quando as mudanças são mais rápidas, essa troca pode exigir mais da bomba. Se a bomba e a ligação não conseguem manter a mesma pressão nessas condições, o movimento observado no destino muda. Uma bolsa maior pode tornar essa diferença mais importante. Esse é o aspecto que a analogia ajuda a imaginar: **o que está conectado participa do comportamento da fonte**.

### Figura 1 — A bolsa em derivação

```mermaid
flowchart TD
    B["Bomba: varia pressão"] --> N["Divisão"]
    N --> D["Destino"]
    N --> R["Bolsa elástica"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle default stroke:#B8B8B4,stroke-width:2px;
```

**Esquema conceitual:** a bolsa fica em uma derivação, não como um obstáculo em série. As setas mostram relações do modelo; a troca com a bolsa é de ida e volta, embora o fluxograma seja simplificado. Não é um circuito elétrico nem uma medição.

### O que cada elemento representa

| Na analogia | No rig | Até onde a comparação ajuda |
| --- | --- | --- |
| Variação de pressão | Variação de tensão elétrica. | Explica a grandeza que o destino recebe. |
| Movimento de água | Corrente elétrica. | Não descreve a propagação eletromagnética no cabo. |
| Bolsa elástica | Capacitância entre os condutores. | Representa armazenamento e devolução, não consumo permanente de agudos. |
| Bomba e ligação com limitações | Captador e seus controles. | Seu comportamento muda com a frequência; não é uma bomba ideal. |
| Destino conectado | Entrada do pedal ou amplificador. | Também participa da carga sobre a fonte. |

A analogia não prevê o timbre de uma guitarra. Falta nela representar a bobina do captador, sua ressonância e os demais componentes. Não conclua que um cabo guarda notas para soltá-las depois como um delay, ou que agudos viajam mais devagar. Ela serve para visualizar a interação, não para substituir a explicação científica.

## Exemplo prático: três perguntas antes de culpar o cabo

| Pergunta | O que pode mudar no resultado |
| --- | --- |
| A guitarra tem captador passivo ou eletrônica ativa na saída? | A facilidade com que ela alimenta o trecho seguinte pode ser diferente. |
| O cabo ficou mais longo ou tem outra capacitância por metro? | Muda o total que interage com a saída do instrumento. |
| O primeiro pedal está em true bypass ou mantém um buffer no caminho? | Muda qual trecho de cabo fica diretamente ligado ao captador. |

Um **buffer analógico** funciona como uma estação intermediária: recebe o sinal sem exigir tanto da fonte e, com sua própria alimentação, aciona o trecho seguinte. Depois dele, o mesmo cabo pode influenciar muito menos a resposta do captador. Isso não recupera automaticamente agudos já alterados antes da sua entrada. [R4](#r4)

Em uma comparação de cabos, mantenha também o volume da guitarra e o restante das conexões. O controle de volume participa da rede elétrica; mudar sua posição pode alterar a interação. “Mais longo” é informação útil, mas não descreve sozinho a capacitância nem a fonte. [R3](#r3)

## Como funciona

### Impedância é uma relação, não um rótulo de qualidade

Agora podemos dar nome à relação entre o que a fonte oferece e o que o circuito solicita. **Tensão** é diferença de potencial, medida em volts; **corrente** é fluxo de carga elétrica, em amperes. **Impedância** descreve a relação entre ambas para sinais alternados, incluindo a dependência de frequência. Sua unidade é o ohm.

Em muitas conexões de sinal, uma entrada de impedância elevada em relação à saída reduz o carregamento da fonte. “Alta impedância” não significa sinal mais forte nem maior qualidade. Também não se busca igualdade de impedâncias como regra para uma guitarra entrando em pedal. Conexões de potência e alto-falante têm outros requisitos, explicados em [BTS-A08](../BTS-A08/article.md). [R2](#r2)

### O cabo acrescenta capacitância

Os condutores separados pelo isolante se comportam como uma capacitância distribuída. Nos cabos usuais de instrumento e na faixa de áudio, um modelo concentrado pode ser útil. A bobina do captador acrescenta **indutância**, associada à sua resposta à variação de corrente. Com as capacitâncias e perdas, pode haver uma ressonância: uma região de maior resposta que muda conforme a conexão. [R1](#r1)

Isso explica por que não atribuímos uma quantidade fixa de “perda de agudos por metro” a toda guitarra. O cabo participa de um sistema, e os controles e a entrada mudam esse sistema.

### O que um buffer muda

Em termos técnicos, o buffer pode combinar impedância de entrada alta com impedância de saída baixa. Assim ele reduz a interação da fonte original com o cabo posterior. Sua margem de sinal, alimentação e compatibilidade continuam importando. Um buffer não é garantia de conexão adequada a qualquer entrada de linha ou saída de potência. [R4](#r4)

## Para quem quer ir mais fundo

A mensagem prática já está completa: comparar cabos exige considerar instrumento, entrada e posição do buffer. A seção seguinte é opcional e formaliza apenas parte desse comportamento.

### A engenharia por trás: um modelo simples

Um circuito equivalente pode representar o captador por uma fonte de tensão com resistência e indutância da bobina em série. No ponto de saída ficam, em paralelo conforme a ligação, as capacitâncias do captador e do cabo, os controles e a impedância da entrada. O diagrama abaixo mostra a topologia simplificada, não símbolos de montagem.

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

**Esquema conceitual:** R indica resistência e L, indutância. Os ramos finais compartilham uma referência de retorno, omitida nesta representação funcional. O cabo não é um capacitor colocado em série. O circuito completo depende da fiação do instrumento. [R1](#r1)

Se simplificarmos ainda mais a fonte para uma resistência `R` e a carga para uma capacitância `C`, com entrada de resistência muito alta, obtemos um passa-baixas RC. Sua frequência de corte é `fc = 1 / (2πRC)`.

Com os valores **ilustrativos** `R = 20 kΩ` e `C = 500 pF`, `fc ≈ 15,9 kHz`. Ao dobrar C para `1.000 pF`, `fc ≈ 7,96 kHz`. No corte, a amplitude é aproximadamente 0,707 do valor de baixa frequência, cerca de −3 dB.

Essa conta foi preservada para mostrar uma tendência do modelo. Ela não prevê a resposta de uma guitarra real: omite indutância, controles, capacitâncias internas e entrada finita. Não é medição nem receita para escolher um cabo. [R3](#r3)

## Mitos e equívocos comuns

**“Alta impedância significa sinal mais forte.”** Amplitude e relação entre tensão e corrente são coisas diferentes.

**“True bypass torna o cabo irrelevante.”** O circuito de efeito pode sair do caminho, mas cabos e conectores continuam ligados. [R4](#r4)

**“A capacitância simplesmente consome os agudos.”** Ela armazena e devolve energia. A mudança de resposta depende da interação com o restante do circuito.

## O que aprendemos

Se a guitarra mudou de brilho ao trocar um cabo, investigue a combinação: captador, controles, cabo e entrada. Um buffer pode mudar a interação com o trecho posterior. Esse entendimento ajuda a interpretar o rig sem declarar que um comprimento ou uma tecnologia de bypass é sempre melhor.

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
