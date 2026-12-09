# Quanto custa uma cadeia completa?

> Por que somar tempos de plugins isolados pode errar o custo do rig?

<!-- BTS-060; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Um gate, um equalizador, um amplificador virtual e um reverb parecem leves quando avaliados separadamente. Ao juntá-los, porém, a sessão precisa transportar dados entre etapas, preparar canais e entregar tudo a tempo. Cada efeito também recebe agora o som que o anterior produziu.

Medir a cadeia inteira é uma maneira de reencontrar esse trabalho comum. A soma dos efeitos isolados continua útil como referência, desde que não seja confundida com uma medição do conjunto.

## Acrescentar e observar o que mudou

Começamos por uma condição de referência: o mesmo caminho no host, sem os efeitos que serão acrescentados. Ela já pode ter custo de chamada, cópia ou mistura. Depois inserimos uma etapa por vez, conservando o restante da configuração e o sinal de entrada da cadeia.

Essa organização permite observar o custo adicional em cada passagem. Não isola magicamente o tempo puro do efeito novo: ao inseri-lo, mudam também o caminho dos dados, o estado do conjunto e possivelmente o sinal que chega aos seguintes.

```mermaid
flowchart TD
    B["Caminho de referência"] --> G["Acrescentar gate"]
    G --> E["Acrescentar equalizador"]
    E --> A["Acrescentar amplificador virtual"]
    A --> R["Acrescentar reverb"]
    R --> V["Comparar tempos e entregas da cadeia"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Sequência de configurações para comparação:** as setas indicam adições ao ensaio, não um resultado de custo medido.

Uma cadeia é um grafo de processadores e conexões; a documentação AudioProcessorGraph do JUCE oferece um exemplo dessa representação. [R1](#r1) Representar as ligações ajuda a declarar o que foi incluído em cada medição.

## Ler o acréscimo sem inventar uma causa

Considere esta coleção de tempos hipotéticos por bloco:

| Configuração | Total ilustrativo | Diferença para a anterior |
| --- | --- | --- |
| Referência | 12 µs | — |
| Com gate | 19 µs | 7 µs |
| Mais equalizador | 30 µs | 11 µs |
| Mais amplificador | 96 µs | 66 µs |
| Mais reverb | 140 µs | 44 µs |

As diferenças somam 128 µs; com os 12 µs iniciais, recuperamos o total de 140 µs. É uma decomposição aritmética da tabela. Não prova que o amplificador levaria exatamente 66 µs se executado sozinho.

Suponha ainda que os quatro efeitos isolados somassem 118 µs em outro teste. Junto da referência, teríamos uma previsão de 130 µs, 10 a menos que o conjunto da tabela. Esses 10 µs seriam uma diferença a investigar, não uma medida automática de “custo do sistema operacional”.

## O áudio que circula também importa

Um gate pode entregar silêncio em parte da frase. Um reverb ainda pode guardar uma cauda quando a entrada para. Plugins podem tomar caminhos de execução diferentes conforme entrada, estado e modo. A documentação AudioProcessor distingue processamento, preparação, estado e duração da cauda. [R2](#r2)

Por isso, a comparação precisa informar o material usado, a preparação e se observa execução contínua, começo da sessão ou troca de preset. Abrir e fechar janelas pode ser outra condição relevante, mas deve aparecer como mudança declarada.

## Para quem quer ir mais fundo

Comparar totais médios é apenas uma parte. Cada configuração precisa conservar quantidade de observações, distribuição temporal, maior duração observada e falhas. O caminho que ganhou pouco na média pode ter passado a produzir chamadas muito mais demoradas em alguns momentos.

A medição da cadeia inteira deve ser confrontada com a sessão real, incluindo o prazo de entrega. Um benchmark isolado pode ajudar a localizar trabalho, mas diferenças de preparação e de contexto precisam continuar visíveis. Aquecimento e repetição são tratados no guia do Google Benchmark. [R3](#r3)

O ensaio incremental mostra em qual mudança procurar. Para dizer por que ela custou mais, precisamos observar também o que aconteceu ali.

## Próximos conteúdos

[Anterior: orçamento de 125 µs](../BTS-059/article.md) · [Próximo: oito amplificadores simultâneos](../BTS-061/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Tabela inventada para desenvolver o método; nenhum plugin ou rig foi medido.

### R1

JUCE. [AudioProcessorGraph](https://docs.juce.com/master/classjuce_1_1AudioProcessorGraph.html). Nós e conexões do processamento.

### R2

JUCE. [AudioProcessor](https://docs.juce.com/master/classjuce_1_1AudioProcessor.html). Preparação, blocos, estado e cauda.

### R3

Google Benchmark. [User Guide](https://google.github.io/benchmark/user_guide.html). Preparação e repetição de medições.
