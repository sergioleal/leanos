# Processamento multitaxa

> Como uma cadeia pode trabalhar em mais de uma taxa sem mudar a sessão?

<!-- BTS-052; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

A sessão está em 48 kHz, mas uma distorção trabalha internamente em 192 kHz. Depois dela, outro efeito usa 96 kHz. O projeto não precisa trocar de taxa a cada vez que um desses plugins entra: cada um pode receber e devolver áudio na taxa combinada com o host, organizando seu trabalho por dentro.

Processamento multitaxa é o uso de taxas diferentes em partes de um sistema. O [oversampling](../BTS-051/article.md) é um caso importante, mas a ideia também inclui reduzir taxas e organizar conversões entre etapas com necessidades distintas.

## A mesma duração, outra quantidade de amostras

Um trecho de 1 ms contém 48 amostras a 48 kHz ou 192 amostras a 192 kHz. A duração não mudou. Mudou quantos valores descrevem esse intervalo. A conversão precisa preservar o andamento e a altura do áudio ao construir a nova sequência.

Na subida de taxa, a interpolação calcula os valores necessários. Na descida, é preciso filtrar o que não cabe na taxa menor antes de reduzir a sequência. Bancos e estruturas de filtros multitaxa organizam essas operações para evitar cálculos desnecessários. [R1](#r1)

```mermaid
flowchart TD
    I["Host a 48 kHz"] --> A["Plugin A sobe para 192 kHz"]
    A --> B["Processa e retorna a 48 kHz"]
    B --> C["Plugin B sobe para 96 kHz"]
    C --> D["Processa e retorna a 48 kHz"]
    D --> O["Host continua a 48 kHz"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Cadeia hipotética:** cada plugin retorna à taxa do host antes do seguinte. Não representa um produto ou uma taxa medida.

## Dois seletores não contam toda a história

Se dois plugins em sequência usam oversampling 4× e cada um devolve áudio a 48 kHz, ambos podem processar suas etapas internas a 192 kHz. O segundo não recebe automaticamente 192 kHz do primeiro. Não surgem 16 vezes a taxa da sessão apenas porque há dois seletores em 4×.

Uma multiplicação ocorre quando as conversões estão de fato aninhadas: por exemplo, uma etapa já a 96 kHz sobe mais quatro vezes e chega a 384 kHz, oito vezes os 48 kHz iniciais. A topologia decide a conta.

Essa diferença importa para o trabalho e para os filtros envolvidos. Subir e descer em cada plugin não é necessariamente equivalente a manter vários efeitos dentro de uma única região de taxa maior. Mas também não basta redesenhar as setas para afirmar que uma arquitetura soará melhor: filtros, efeitos e condições precisam ser conhecidos.

## O efeito precisa saber onde está trabalhando

Um delay de 10 ms exige 480 amostras a 48 kHz e 1.920 a 192 kHz. Se copiássemos o número 480 para a etapa de 192 kHz, obteríamos apenas 2,5 ms. O controle musical continuou dizendo “tempo”; a representação interna precisou acompanhar a taxa.

Filtros também precisam ser projetados para a relação entre a frequência desejada e a taxa local. A mesma coleção de coeficientes aplicada sem ajuste em outra taxa pode atuar sobre outra região do som. Por isso, converter o áudio e preparar o processamento para a taxa escolhida são trabalhos relacionados. A implementação de oversampling do JUCE exemplifica a preparação e o processamento em etapas. [R2](#r2)

## Para quem quer ir mais fundo

Multitaxa não significa necessariamente que há vários relógios físicos independentes. Um programa pode calcular 192.000 valores por segundo de áudio para uma etapa enquanto todo o caminho externo segue um único relógio. Ajustar diferenças contínuas entre relógios de equipamentos é outro problema, discutido em [O relógio do áudio digital](../../season-01/BTS-009/article.md).

Também não devemos confundir a taxa interna de um efeito com a arquitetura do conversor da interface. São lugares diferentes do caminho. Identificar onde a taxa muda permite perguntar quais filtros atuam ali, quanto trabalho foi acrescentado e qual espera essa implementação introduz.

## Próximos conteúdos

[Anterior: oversampling](../BTS-051/article.md) · [Próximo: cadeias seriais e paralelas](../BTS-053/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Taxas e tempos calculados em exemplos; nenhuma cadeia foi medida.

### R1

Julius O. Smith III. [Multirate Filter Banks](https://www.dsprelated.com/freebooks/sasp/Multirate_Filter_Banks.html). Interpolação, decimação e organização de filtros multitaxa.

### R2

JUCE. [Oversampling](https://docs.juce.com/master/classjuce_1_1dsp_1_1Oversampling.html). Preparação, estágios e processamento nas taxas internas.
