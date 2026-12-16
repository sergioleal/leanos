# 192 kHz é sempre pior para o processamento?

> O que precisa ficar igual quando comparamos taxas de amostragem?

<!-- BTS-057; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Ao trocar uma sessão de 48 para 192 kHz, o computador passa a lidar com quatro vezes mais amostras por segundo em cada canal. Parece que bastaria multiplicar a carga por quatro. Só que o trabalho também chega organizado em blocos, e o efeito pode mudar sua maneira de calcular quando a taxa muda.

Para entender o custo, precisamos escolher o que estamos mantendo igual: a quantidade de amostras de cada bloco, o tempo que ele representa ou a função musical que a cadeia precisa cumprir.

## Um bloco menor no tempo

Com 64 amostras a 48 kHz, cada bloco representa cerca de 1,333 ms. A 192 kHz, as mesmas 64 representam 0,333 ms. Se todo o resto fosse igual, o programa precisaria atender quatro vezes mais blocos por segundo.

Isso não significa que cada tarefa dispõe exatamente de todo esse intervalo: o prazo efetivo depende de como o host e a API organizam a entrega. [R1](#r1) Mas a conta já mostra por que comparar apenas “buffer 64” esconde uma mudança importante.

Se a intenção for conservar 1 ms de áudio por bloco, precisaremos de 48 amostras a 48 kHz e 192 a 192 kHz, quando esses tamanhos forem aceitos. Agora temos a mesma quantidade de blocos por segundo, cada um com mais valores para processar.

```mermaid
flowchart TD
    P["Comparar 48 e 192 kHz"] --> N["Mesmo número de amostras"]
    P --> T["Mesma duração por bloco"]
    N --> A["Mais blocos por segundo"]
    T --> B["Mais amostras por bloco"]
    A --> R["Medir tempo, falhas e função mantida"]
    B --> R
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Comparação conceitual:** condições diferentes exigem leituras diferentes. Não há medição de CPU no diagrama.

## O trabalho não é só atravessar amostras

Imagine, num modelo inventado, uma etapa que gasta 5 µs para organizar cada chamada e mais 0,25 µs por amostra de um canal. Um bloco de 48 amostras custa 17 µs; um de 192 custa 53 µs. Mantendo mil blocos por segundo, são 17 e 53 ms de trabalho por segundo, respectivamente.

A quantidade de amostras quadruplicou; o custo desse modelo cresceu cerca de 3,12 vezes, porque uma parte era fixa por chamada. Os valores servem para abrir a conta, não para estimar um plugin real. Outros algoritmos têm relações distintas e também podem mudar os próprios parâmetros internos.

Um delay de mesmo tempo precisa guardar mais amostras na taxa maior. Uma distorção pode usar uma taxa interna elevada mesmo com o host a 48 kHz. Se o modo de oversampling mudar entre as condições, comparar as taxas do projeto já não compara o mesmo trabalho interno. A implementação do JUCE exemplifica as etapas e os filtros envolvidos nessa conversão. [R2](#r2)

## Para quem quer ir mais fundo

Uma comparação precisa registrar taxa aceita, bloco, canais, versão, modo de qualidade, oversampling e o sinal que percorre os efeitos. Depois observa tempo por chamada, trabalho por segundo e falhas na sessão. Exportar um arquivo depressa e sustentar monitoramento ao vivo continuam sendo tarefas diferentes.

“Pior” também pede um objetivo. Mais trabalho pode ser indesejado num rig já perto do prazo, enquanto outra tarefa pode justificar um modo de processamento diferente. O número 192 kHz não estabelece sozinho melhora audível, pior som ou menor latência física.

## Próximos conteúdos

[Anterior: USB e Thunderbolt](../BTS-056/article.md) · [Próximo: custo de um plugin](../BTS-058/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Modelo de custo e durações calculados; nenhum benchmark em taxas diferentes foi executado.

### R1

PortAudio. [Buffering, Latency and Timing Implementation Guidelines](https://github.com/PortAudio/portaudio/wiki/BufferingLatencyAndTimingImplementationGuidelines). Tamanhos e adaptação de blocos, entrega e prazos.

### R2

JUCE. [Oversampling](https://docs.juce.com/master/classjuce_1_1dsp_1_1Oversampling.html). Taxas internas, filtragem e preparação do processamento.
