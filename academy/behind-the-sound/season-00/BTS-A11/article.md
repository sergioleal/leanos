# O áudio analógico tem latência?

> O som de um rig analógico chega instantaneamente aos seus ouvidos?

<!-- BTS-A11; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Você toca diante de um amplificador e depois se afasta alguns metros. Mesmo sem acrescentar aparelho algum, muda o tempo que o som leva para chegar. Um delay analógico torna essa diferença ainda mais evidente: ele foi projetado justamente para atrasar parte do sinal.

Vamos acompanhar o tempo nos trechos elétrico, eletromecânico e acústico do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico). A palavra “analógico” não elimina o tempo de propagação nem a dinâmica dos circuitos.

## Modelo mental: o tempo de uma viagem

Uma viagem pode incluir deslocamento e etapas intermediárias. Informar só o tempo de um trecho não diz quando você chegará ao destino. No rig, o som também percorre um caminho: circuitos, reprodução e distância até o ouvido.

A viagem representa a soma de trechos definidos; o deslocamento pelo ar corresponde à distância entre caixa e ouvinte. A resposta de um filtro não é necessariamente uma espera seguida de uma cópia perfeita da entrada. Esse é um limite importante da comparação.

Musicalmente, afastar-se da caixa já muda um tempo do percurso sem mudar a eletrônica. Ao comparar equipamentos, pergunte onde começa e termina o número de latência. Uma medida elétrica e o tempo até o ouvido respondem a perguntas diferentes.

```mermaid
flowchart TD
    I["Instrumento"] --> E["Circuitos e efeitos"]
    E --> C["Alto-falante"]
    C -. "distância no ar" .-> O["Ouvinte"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o tempo observado depende de quais pontos foram escolhidos como início e fim. Não há um único valor de “latência do analógico”.

## O que é e por que importa

Chamar uma cadeia de “sem latência” pode significar informalmente que ela não tem o atraso característico de certa monitoração digital. Como descrição física, porém, isso é impreciso. É melhor especificar o percurso e distinguir **propagação**, **resposta temporal**, **atraso de grupo** e **efeito de delay intencional**.

Não é necessário considerar todo atraso como um problema. Um eco musical é atraso desejado. A importância para a execução depende do caminho de monitoração e da tarefa; não vamos deduzir um limite universal de percepção a partir de um cálculo de distância.

## Como funciona

### O som leva tempo no ar

No ar próximo de 20 °C, uma aproximação usual é `c ≈ 343 m/s`. Para um percurso direto de distância `d`, `t = d/c`. Temperatura e meio alteram a velocidade; reflexões percorrem outros caminhos. [R1](#r1)

| Distância do percurso direto | Tempo aproximado |
| --- | --- |
| 0,5 m | 1,46 ms |
| 1 m | 2,92 ms |
| 3 m | 8,75 ms |
| 5 m | 14,58 ms |

São valores **calculados**, não medições do seu rig. A tabela descreve somente a propagação acústica direta, sem somar os demais estágios.

### Circuitos também têm uma resposta no tempo

Filtros e alto-falantes podem alterar a forma e o tempo de diferentes componentes. Essa resposta não precisa equivaler a uma única espera. A explicação formal de atraso de grupo está no aprofundamento opcional. [R2](#r2)

### Há atraso elétrico e atraso deliberado

O sinal elétrico também se propaga com velocidade finita; a velocidade depende do meio e da construção da conexão. Para ilustrar a escala, **suponha** uma velocidade de propagação de `2 × 10⁸ m/s`: um cabo de 10 m teria 50 ns, ou 0,00005 ms. Esse é um modelo hipotético, não uma especificação de todo cabo. Não confunda propagação com as alterações de frequência estudadas em [BTS-A03](../BTS-A03/article.md).

Um delay BBD usa estágios que transferem valores analógicos com comando de clock. O atraso faz parte do funcionamento. O sinal direto pode seguir outro caminho e ser somado ao atrasado. Assim, “há clock” não prova que o áudio foi convertido em números. [R3](#r3)

## Exemplo prático: comparar percursos equivalentes

Imagine um sistema cujo trecho eletrônico medido por outra pessoa leve 2 ms. Se a caixa estiver a 3 m do músico, a propagação direta acrescentaria aproximadamente 8,75 ms nas condições da tabela: o percurso simplificado totalizaria 10,75 ms.

Essa soma é uma **estimativa construída**, não uma medição desse sistema. Ela só é válida se os 2 ms e os 8,75 ms corresponderem a trechos em sequência sem sobreposição. Se a medição eletrônica já incluísse a captura acústica, somar novamente a distância contaria uma parcela duas vezes.

Para comparar rigs, identifique onde o tempo começa e termina: entrada elétrica e saída elétrica, evento mecânico e saída elétrica ou evento e som no ouvido. Um tempo de conversão não descreve sozinho a experiência completa de monitoração.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### Circuitos respondem ao longo do tempo

Filtros e sistemas eletromecânicos não são necessariamente cópias instantâneas da entrada. Uma rede RC tem uma constante de tempo relacionada a `R × C`; a resposta a uma mudança se estabelece ao longo do tempo. Isso não significa que a saída fica completamente parada e depois começa como uma cópia simplesmente deslocada.

Filtros podem apresentar fase dependente da frequência. O **atraso de grupo** descreve a inclinação dessa fase em relação à frequência angular, sob um modelo linear: `τg = −dφ/dω`. Ele é útil para analisar componentes ou envelopes, mas não é automaticamente um único tempo de chegada de qualquer forma de onda. [R2](#r2)

## Mitos e equívocos comuns

**“Toda mudança de fase é um atraso fixo.”** Um atraso fixo ideal produz uma relação específica de fase com a frequência. Um filtro pode ter outra relação e alterar também a amplitude. [R2](#r2)

**“Um número de latência explica qualquer sensação ao tocar.”** Nível, posição, resposta dinâmica e conteúdo do sinal também mudam a experiência. O número precisa de método e pontos de referência antes de ser interpretado.

## O que aprendemos

O mundo analógico tem tempo de propagação, respostas transitórias e efeitos de atraso. A tecnologia digital acrescenta outros mecanismos, mas não inventa o tempo no caminho do áudio. O primeiro passo de qualquer comparação é definir o percurso.

## Próximos conteúdos

[Anterior: ruído e microfonia](../BTS-A10/article.md) · [Próximo: do rig analógico ao digital](../BTS-A12/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Todos os tempos numéricos deste artigo são cálculos ou hipóteses identificadas; não foram realizados ensaios de latência.

### R1

OpenStax. *University Physics, Volume 1*, §17.2, [Speed of Sound](https://openstax.org/books/university-physics-volume-1/pages/17-2-speed-of-sound). Velocidade e dependência da temperatura.

### R2

Analog Devices / Hank Zumbahlen. [AN-649](https://www.analog.com/en/resources/app-notes/AN-649.html), respostas de fase, impulso e atraso de grupo. Base para distinguir resposta de filtro de um deslocamento fixo ideal.

### R3

BOSS. [The Delay Pedal Glossary](https://articles.boss.info/the-delay-pedal-glossary/) e [DM-2W](https://www.boss.info/global/products/dm-2w/), descrição de linha de atraso BBD analógica. Exemplo de tecnologia, sem transportar valores de um produto para toda cadeia.
