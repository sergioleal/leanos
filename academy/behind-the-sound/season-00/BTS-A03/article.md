# O que realmente viaja pelo cabo do instrumento?

> Por que trocar o comprimento do cabo pode mudar os agudos de uma guitarra?

<!-- BTS-A03; Behind the Sound; Temporada 0; versão 0.1; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Você usa a mesma guitarra, o mesmo amplificador e os mesmos ajustes. Com um cabo mais longo, o resultado pode parecer menos brilhante. Para explicar isso, saímos do [captador](../BTS-A02/article.md) e examinamos a ligação entre **fonte**, **cabo** e **entrada do próximo equipamento**.

```mermaid
flowchart TD
    F["Fonte: captador e controles"] --> C["Cabo: condutores e capacitância"]
    C --> E["Carga: entrada do pedal ou amplificador"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o comportamento depende do conjunto, não apenas do cabo. Os blocos pertencem ao trecho elétrico do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico).

## O que é e por que importa

**Tensão** é diferença de potencial entre dois pontos, medida em volts. **Corrente** é fluxo de carga elétrica, medido em amperes. A entrada não recebe apenas “volts sem corrente”: as duas grandezas fazem parte do circuito, inclusive no caminho de retorno.

Um cabo não transporta a onda sonora pelo seu interior. Ele integra uma conexão elétrica. A tensão que aparece na entrada depende da fonte e do que está conectado a ela; não é garantido que seja exatamente a tensão que existiria com a fonte sem carga.

## Como funciona

### Impedância é uma relação, não um rótulo de qualidade

**Impedância**, representada por `Z` e expressa em ohms, relaciona tensão e corrente em sinais alternados. Pode variar com a frequência e incluir efeitos de resistência, capacitância e indutância. O captador magnético é uma bobina: tratá-lo como um resistor constante é uma simplificação importante. [R1](#r1)

Em muitas interligações de sinal de áudio, procuramos uma entrada com impedância bem maior que a impedância de saída da fonte, para reduzir seu carregamento. Não se busca igualdade de impedâncias como regra geral para guitarra entrando em pedal. Conexões de potência com alto-falantes têm outros requisitos e serão discutidas em BTS-A08. [R2](#r2)

### O cabo acrescenta capacitância

Os condutores separados por um isolante formam uma capacitância distribuída. Em uma aproximação para cabos curtos nas frequências de áudio, podemos somar essa capacitância em um componente equivalente. Ela interage com a impedância da fonte e com a entrada, alterando a resposta em frequência. [R3](#r3)

No sistema real, a indutância do captador pode formar uma ressonância com a capacitância total. Alterar o cabo pode deslocar essa região e modificar o brilho; não é apenas um controle simples que reduz igualmente todos os agudos.

### O que um buffer muda

Um buffer analógico pode oferecer entrada de alta impedância e saída de baixa impedância. Isso reduz a influência da capacitância do cabo **depois** dele sobre a fonte anterior. Ele não recupera automaticamente agudos já alterados no trecho entre a guitarra e sua entrada. Seu projeto e seu posicionamento importam. [R4](#r4)

## A engenharia por trás: um modelo simples

Para uma fonte puramente resistiva `R` alimentando uma capacitância `C`, com entrada de resistência muito alta, a frequência de corte do modelo passa-baixas é:

`fc = 1 / (2πRC)`.

Imagine, apenas para cálculo, `R = 20 kΩ` e `C = 500 pF`. Então `fc ≈ 15,9 kHz`. Se `C` subir para `1.000 pF`, `fc ≈ 7,96 kHz`. No corte, a amplitude é aproximadamente 0,707 do valor de baixa frequência, cerca de −3 dB.

Esses números são **hipóteses ilustrativas**, não especificações de um captador ou uma medição de cabo. A fórmula não prevê sozinha a resposta de uma guitarra: faltam indutância, potenciômetros, capacitâncias internas e impedância real da entrada. O valor didático é mostrar por que multiplicar `R` ou `C` altera o resultado.

## Exemplo prático: ler a conexão antes de culpar o cabo

Considere três perguntas sobre um rig:

| Pergunta | Por que ajuda |
| --- | --- |
| O captador é passivo ou há eletrônica ativa na saída? | A impedância de saída pode ser muito diferente. |
| Qual é o comprimento e a capacitância por metro do cabo? | Comprimento sozinho não descreve toda a capacitância. |
| O primeiro pedal está em true bypass ou mantém um buffer ativo? | Isso muda qual trecho de cabo fica diretamente ligado à fonte. |

Se o volume da guitarra for alterado, a própria rede de saída também muda. Uma comparação cuidadosa precisa manter os ajustes e as conexões definidos. Não é preciso comprar um equipamento ou desmontar o instrumento para entender essas relações; documentação disponível pode esclarecer a arquitetura.

## Mitos e equívocos comuns

**“Alta impedância significa sinal mais forte.”** Impedância de saída e amplitude são grandezas diferentes. É possível ter sinal pequeno com alta impedância ou sinal maior com baixa impedância.

**“True bypass torna o cabo irrelevante.”** O bypass pode remover o circuito de efeito do percurso, mas os cabos e conectores continuam conectados. [R4](#r4)

## O que aprendemos

O cabo participa de um circuito com fonte e carga. A capacitância, a impedância da fonte e a entrada do equipamento ajudam a explicar mudanças de timbre. Saber essas relações é mais útil que atribuir um caráter sonoro universal a todo cabo de determinado comprimento.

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
