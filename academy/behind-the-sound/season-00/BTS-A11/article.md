# O áudio analógico tem latência?

> O som de um rig analógico chega instantaneamente aos seus ouvidos?

<!-- BTS-A11; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Dê alguns passos para longe do amplificador. O equipamento continua igual, mas o som agora leva mais tempo para chegar aos seus ouvidos. A diferença de timbre e de volume costuma chamar atenção primeiro; o tempo de percurso também mudou.

A palavra *analógico* não faz o sinal chegar instantaneamente. Ela diz respeito à forma de representação, não à ausência de tempo entre tocar e ouvir.

## Os metros entre a caixa e você

No ar próximo de 20 °C, o som percorre aproximadamente 343 metros por segundo. Isso significa cerca de 2,92 milissegundos por metro. A 3 m da caixa, o percurso direto leva aproximadamente 8,75 ms; a 5 m, cerca de 14,58 ms. São valores calculados para essas condições, sem contar a eletrônica. Temperatura e meio alteram a velocidade, e as reflexões fazem caminhos mais longos. [R1](#r1)

```mermaid
flowchart TD
    I["Instrumento"] --> E["Circuitos e efeitos"]
    E --> C["Alto-falante"]
    C -. "distância no ar" .-> O["Ouvinte"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

Essa distância participa da monitoração mesmo com um amplificador inteiramente analógico. Não é preciso acrescentar um computador para existir tempo entre a execução e a escuta.

Também não se pode deduzir desses números um limite universal de percepção. A tarefa musical, o nível, a posição e a resposta dinâmica do equipamento influenciam a experiência. Um tempo isolado não explica tudo o que alguém sente ao tocar.

## A resposta dos circuitos

Um filtro pode alterar tanto a intensidade quanto a relação de fase entre frequências. Por isso, sua resposta no tempo nem sempre equivale a esperar alguns milissegundos e entregar uma cópia intacta do sinal. Alto-falantes também têm uma resposta ao longo do tempo. [R2](#r2)

Já num pedal de delay, atrasar é justamente a função desejada. Um delay analógico BBD transfere valores analógicos por estágios comandados por um clock. A presença desse clock não transforma os valores em números digitais. O caminho atrasado pode ser somado ao direto, formando as repetições que você ouve. [R3](#r3)

O sinal elétrico também se propaga com velocidade finita. Num cabo de instrumento, esse tempo pode ser muito menor que o percurso pelo ar. Isso não elimina as mudanças de timbre causadas pela interação entre cabo e captador, discutidas em [BTS-A03](../BTS-A03/article.md): propagação e resposta em frequência são questões diferentes.

## Onde a medição começa e termina?

Imagine que o trecho eletrônico de um sistema tenha um atraso medido de 2 ms. Com a caixa a 3 m do músico, o percurso acústico direto acrescentaria cerca de 8,75 ms nas condições anteriores. A soma simplificada daria 10,75 ms.

É uma estimativa construída para esse exemplo, não uma medição de um rig. Ela só faz sentido se os dois números cobrirem trechos consecutivos, sem sobreposição. Se a primeira medida já tivesse incluído a captura do som no ambiente, acrescentar de novo a distância contaria o mesmo trecho duas vezes.

Ao encontrar uma especificação de latência, procure esses pontos de referência. Entrada elétrica até saída elétrica é uma medida; movimento da corda até som no ouvido é outra. Isso vale tanto para comparar equipamentos quanto para entender uma mudança no próprio palco.

## Para quem quer ir mais fundo

Para calcular a propagação direta pelo ar, usamos `t = d/c`, com distância `d` e velocidade `c`. A mesma relação vale num modelo de propagação elétrica: supondo `2 × 10⁸ m/s`, um cabo de 10 m teria 50 ns, ou 0,00005 ms. A velocidade foi escolhida para ilustrar a escala; não é uma especificação de qualquer cabo.

Uma rede RC tem uma constante de tempo relacionada a `R × C`. Sua resposta a uma mudança se estabelece ao longo do tempo, mas não fica simplesmente parada para depois começar como uma cópia deslocada da entrada.

O **atraso de grupo** descreve a inclinação da fase em relação à frequência angular, sob um modelo linear: `τg = −dφ/dω`. É útil para estudar componentes do sinal e envelopes. Não equivale automaticamente a um único tempo de chegada de qualquer forma de onda. Um atraso fixo ideal produz uma relação específica entre fase e frequência; um filtro pode apresentar outra relação e também alterar amplitudes. [R2](#r2)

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
