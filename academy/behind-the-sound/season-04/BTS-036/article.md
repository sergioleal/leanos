# Como utilizar múltiplos núcleos?

> Por que acrescentar pistas e acrescentar efeitos à mesma pista podem pesar de formas diferentes?

<!-- BTS-036; Behind the Sound; Temporada 4; versão 0.1; 2026-12-09; estado Pronto para publicação direta; revisão autoral e técnica concluída. Ficha em publication.md. -->

Você distribui efeitos entre várias pistas e o projeto continua tocando. Depois coloca uma cadeia pesada na guitarra ao vivo, e a sessão começa a falhar mesmo com núcleos aparentemente livres. O computador tem várias possibilidades de trabalho, mas aquela cadeia não oferece necessariamente trabalho independente para todas elas.

Se um delay está depois do drive, ele precisa receber o resultado do drive. Para o mesmo trecho, não pode simplesmente calcular a entrada que ainda não existe. A ordem musical dos efeitos também cria dependências de processamento.

## Duas pistas podem ser preparadas lado a lado

Uma pista de voz e uma de guitarra, sem dependência entre seus processamentos, podem oferecer trabalho simultâneo. Quando ambas chegam a um barramento comum, a mistura precisa dos resultados correspondentes.

É como preparar duas partes de um arranjo separadamente antes de reuni-las. Dividir o trabalho ajuda até o ponto em que alguém precisa do resultado da outra parte. No software, o host precisa identificar essas dependências e organizar as tarefas; a quantidade de núcleos não faz isso sozinha.

```mermaid
flowchart TD
    I["Dados do próximo trecho"] --> A["Cadeia A: exemplo 0,6 ms"]
    I --> B["Cadeia B: exemplo 0,4 ms"]
    A --> S["Soma comum: exemplo 0,2 ms"]
    B --> S
    S --> O["Trecho de saída pronto"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** duas cadeias independentes antes da soma. Tempos construídos para o modelo, sem medição de plugins. A existência de ramos não garante que determinado host os execute em paralelo.

A documentação de AudioProcessorGraph do JUCE mostra processadores e conexões como nós de um grafo. [R1](#r1) O desenho expressa quem entrega dados a quem. Ele é um ponto de partida para analisar dependências, não uma declaração de como toda DAW distribui núcleos.

## O caminho mais longo continua atravessando a sessão

No exemplo, fazer A, depois B, depois a soma leva 1,2 ms. Se A e B começarem juntas e houver recursos para isso, a soma só pode começar quando a mais lenta terminar: 0,6 ms. Com seus 0,2 ms, o resultado fica em 0,8 ms, antes de custos adicionais de coordenação.

O total de trabalho não sumiu. Mudou o que pôde acontecer ao mesmo tempo. Se organizar e reunir as tarefas acrescentar 0,1 ms nesse modelo, o resultado passa a 0,9 ms. São parcelas declaradas, sem sobreposição escondida.

O trecho de dependências que determina esse limite é chamado de **caminho crítico**. Núcleos livres em outras partes não adiantam uma tarefa que ainda precisa do resultado anterior.

## Dentro de um efeito também pode haver paralelismo

Um plugin pode organizar operações independentes dentro de seu próprio algoritmo. Também pode reunir operações sobre vários valores em instruções vetoriais. Isso exige implementação apropriada; não significa que qualquer cadeia de pedais virtuais possa ser repartida igualmente.

Há ainda escolhas que atravessam grupos diferentes, como preparar parte de um trabalho antes ou formar uma linha de produção. Elas podem mudar armazenamento e atraso. Por isso, paralelizar uma sequência ao longo de vários grupos não é automaticamente reduzir a demora de um único grupo ao vivo.

## Para quem quer ir mais fundo

Um limite conhecido do paralelismo é a parte que continua serial. A apresentação da lei de Amdahl no guia CUDA ilustra como essa parte limita o ganho para um trabalho de tamanho fixo. [R2](#r2) O princípio vale para interpretar a divisão do trabalho; não prevê a latência de uma DAW por contar núcleos.

Tarefas muito pequenas também podem custar mais para distribuir e sincronizar do que economizam na execução. Memória compartilhada, disponibilidade dos núcleos e outras tarefas mudam a condição real.

Para entender um projeto, desenhe as dependências que de fato existem: instrumentos virtuais, retornos, sidechains e barramentos também podem criar encontros. O núcleo livre interessa quando existe trabalho pronto que o host consegue colocar nele.

## Próximos conteúdos

[Anterior: CPU mais rápida significa menor latência?](../BTS-035/article.md) · [Próximo: DSP dedicado × CPU × GPU × FPGA](../BTS-037/article.md) · [Temporada 4](../README.md)

## Referências

Consulta: **2026-12-09**. Grafo e tempos ilustrativos; nenhum benchmark ou paralelização executada.

### R1

JUCE. [AudioProcessorGraph](https://docs.juce.com/master/classjuce_1_1AudioProcessorGraph.html). Processadores como nós e conexões entre canais; não usado como garantia de execução multicore.

### R2

NVIDIA. [CUDA C++ Best Practices Guide — Strong Scaling and Amdahl’s Law](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html#strong-scaling-and-amdahl-s-law). Limite de aceleração com parte serial, sem transportar resultados de GPU para áudio.
