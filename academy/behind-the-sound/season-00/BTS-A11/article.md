# O áudio analógico tem latência?

> O som de um rig analógico chega instantaneamente aos seus ouvidos?

<!-- BTS-A11; Behind the Sound; Temporada 0; versão 0.4; 2026-12-08;
revisão de compreensão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Dê alguns passos para longe do amplificador. Além de ouvir outra mistura de graves e agudos, você passou a receber o som um pouco mais tarde. A caixa está mais distante; o som precisa percorrer mais ar até chegar aos seus ouvidos.

Nada digital foi acrescentado. O tempo de percurso já faz parte da escuta de um sistema analógico.

## A distância também entra na resposta ao tocar

No ar próximo de 20 °C, o som percorre cerca de 343 metros por segundo. Parece rápido, mas não é instantâneo. Cada metro representa aproximadamente 2,92 milissegundos de percurso. Um milissegundo é a milésima parte de um segundo. [R1](#r1)

A 3 m da caixa, o som direto leva cerca de 8,75 ms para chegar. A 5 m, cerca de 14,58 ms. Esses números foram calculados para a velocidade indicada; ainda não incluem a resposta dos equipamentos. Reflexões fazem caminhos mais longos, e temperatura e meio alteram a velocidade de propagação.

```mermaid
flowchart TD
    I["Instrumento"] --> E["Circuitos e efeitos"]
    E --> C["Alto-falante"]
    C -. "distância no ar" .-> O["Ouvinte"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o sinal atravessa os equipamentos e, depois da reprodução, o som percorre o espaço até o ouvinte. Para falar do tempo total, precisamos dizer qual é o começo e qual é o fim do percurso.

É por isso que uma especificação elétrica não conta toda a experiência de escuta. Se alguém mediu da entrada à saída de um aparelho, a distância entre a caixa e você ficou fora dessa medida.

Essas contas também não estabelecem um ponto universal a partir do qual qualquer músico percebe atraso. A execução, o caminho de monitoração, o nível e a resposta do equipamento influenciam a sensação. Ao se afastar da caixa, por exemplo, você muda tempo, timbre e volume juntos.

## Quando o atraso é o efeito

Num pedal de delay, esperar é parte da música: a repetição aparece depois da nota tocada. Um delay pode fazer isso com áudio analógico. Numa linha BBD, pequenas quantidades de carga passam por estágios num ritmo controlado por um relógio. O sinal leva tempo para atravessar essa sequência. O funcionamento foi apresentado em [BTS-A05](../BTS-A05/article.md). [R3](#r3)

A presença de um relógio não basta para tornar o áudio digital. Nesse caso, a informação passa por valores elétricos analógicos, não por uma sequência de números que representa o som.

Já um filtro tem outro tipo de resposta no tempo. Ele pode modificar a forma do ataque, não apenas esperar e depois entregar uma cópia idêntica da nota. Dizer que todo efeito do circuito equivale a alguns milissegundos de atraso fixo esconderia essa diferença. [R2](#r2)

O cabo também leva um tempo finito para propagar o sinal elétrico, mas, no exemplo do aprofundamento, ele é muito menor que o percurso do som pelo ar. Isso não significa que o cabo seja incapaz de mudar o timbre. Em [BTS-A03](../BTS-A03/article.md), a questão era sua interação elétrica com o captador, não uma longa espera para a nota atravessar o fio.

## Quais tempos podem ser somados?

Suponha que um trecho eletrônico tenha 2 ms de atraso. Se depois dele uma caixa estiver a 3 m do músico, acrescentaríamos aproximadamente 8,75 ms de percurso direto pelo ar, nas condições anteriores. O total simplificado seria 10,75 ms.

É uma conta ilustrativa, não uma medição de rig. Ela funciona porque os dois trechos vêm um depois do outro. Se os 2 ms tivessem sido medidos até um microfone na posição do músico, a distância acústica já estaria incluída. Somá-la novamente contaria a mesma parte duas vezes.

Por isso, ao comparar números de latência, procure os pontos usados na medida. Da entrada elétrica à saída elétrica é um percurso. Do movimento da corda ao som no ouvido é outro. Ambos podem ser úteis, mas respondem a perguntas diferentes.

## Para quem quer ir mais fundo

A propagação direta pode ser calculada por `t = d/c`: tempo é distância dividida pela velocidade. Para o ar a aproximadamente 20 °C, usamos `c ≈ 343 m/s`.

Aplicando a mesma relação a uma hipótese de propagação elétrica de `2 × 10⁸ m/s`, um cabo de 10 m daria 50 ns, ou 0,00005 ms. Essa velocidade foi suposta para mostrar a escala; não é uma especificação universal de cabos.

A resposta de um circuito exige outro cuidado. Numa rede RC, o capacitor acumula ou devolve carga enquanto a corrente passa pela resistência. Depois de uma mudança na entrada, a tensão não precisa assumir imediatamente o novo valor: pode se aproximar dele gradualmente. A constante de tempo `R × C` caracteriza essa evolução. Isso é diferente de uma saída parada que, depois de uma espera, reproduz tudo sem alteração.

Um filtro também pode deslocar de maneira diferente as oscilações de cada frequência. Essa relação é descrita pela fase. O **atraso de grupo** analisa quanto esse deslocamento muda de uma frequência para as vizinhas. No modelo linear, escrevemos `τg = −dφ/dω`: φ é a fase em radianos e ω é a frequência angular, `2πf`, em radianos por segundo. A derivada indica a variação da fase com essa frequência; o resultado tem unidade de tempo. Ele ajuda a estudar como grupos de frequências atravessam o sistema, mas não é automaticamente um único tempo de chegada para qualquer nota ou ataque. [R2](#r2)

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
