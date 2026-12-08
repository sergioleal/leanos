# Como funcionam os conversores ADC e DAC?

> Como uma tensão vira amostras e depois volta a produzir um sinal analógico?

<!-- BTS-005; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

A guitarra entra num cabo; o arquivo gravado contém números. Na reprodução, esses números voltam a comandar uma tensão elétrica que chega aos fones ou ao amplificador. Há duas conversões diferentes nesse percurso, e cada uma precisa respeitar limites físicos.

Para seguir essa passagem, imagine dois trabalhos: primeiro, transformar a variação elétrica em uma sequência que o programa possa guardar; depois, usar a sequência para produzir uma nova variação elétrica. O **ADC** faz o primeiro. O **DAC**, o segundo. Entre eles, você pode guardar a execução, trocar efeitos e reproduzi-la novamente.

## O que o ADC representa

O sinal de áudio é uma tensão que muda com o tempo. Para representá-la digitalmente, precisamos saber dois tipos de informação: quando observamos o sinal e qual amplitude representamos naquele instante.

Uma anotação pode dizer “neste instante, o sinal tinha este valor”. Repetir as anotações ao longo do tempo é a ideia da **amostragem**. A 48 kHz, a sequência de saída reúne 48 mil valores por segundo em cada canal. Mas ainda precisamos escolher o detalhe de cada anotação: como numa régua com marcas disponíveis, uma amplitude entre marcas precisa ser representada por um valor permitido. Essa escolha é a **quantização**. A taxa organiza quando observamos; a precisão organiza o que conseguimos escrever. [R1](#r1)

Isso é um modelo da função do conversor, não uma descrição de todo circuito interno. Um ADC moderno de áudio pode trabalhar internamente em uma taxa maior e usar filtragem digital antes de entregar as amostras na taxa escolhida. O PCM1808, documentado pela Texas Instruments, oferece um exemplo concreto desse tipo de organização. Não é necessário que cada amostra do arquivo corresponda a uma única operação interna simples. [R2](#r2)

```mermaid
flowchart TD
    I["Tensão analógica"] --> F["Entrada e filtragem"]
    F --> A["ADC: representação numérica"]
    A --> N["Amostras digitais"]
    N --> P["Armazenamento ou processamento"]
    P --> D["DAC e reconstrução"]
    D --> O["Sinal analógico de saída"]
    K["Referência de tempo"] -. "conversão" .-> A
    K -. "conversão" .-> D
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    class I,F,O analogico;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
    linkStyle 0,1,5 stroke:#FF5A00;
```

**Esquema conceitual:** a entrada e a saída são sinais elétricos; no meio há representação por amostras. As setas tracejadas indicam referência de tempo, não um segundo áudio. Filtros podem estar distribuídos entre partes analógicas e digitais dentro da conversão.

## Por que há filtros nesse caminho?

Não basta medir o sinal rapidamente sem cuidar do que chega à entrada. Frequências altas demais para a condição de amostragem podem produzir dados que parecem pertencer a outra frequência. Esse problema é o aliasing, desenvolvido em [BTS-006](../BTS-006/article.md).

A filtragem antes da amostragem relevante reduz o conteúdo que causaria essa ambiguidade. Em projetos com conversão em várias taxas, filtros analógicos e digitais dividem esse trabalho. Não se deve imaginar necessariamente um único filtro analógico extremamente abrupto colado à taxa final do arquivo. [R2](#r2)

O nível também precisa caber na entrada. Um ADC tem uma faixa de operação. Se o pré pedir uma tensão além dela, a representação pode chegar ao limite e perder a forma original. Usar mais bits no arquivo não devolve a parte recortada antes da representação.

## Como o DAC produz a saída

Na reprodução, os valores voltam numa ordem e numa taxa definidas. O DAC e os filtros trabalham com essa sequência para formar a tensão de saída. Não é como pegar um lápis e escolher qualquer linha entre pontos: a resposta do conjunto determina como as contribuições das amostras se combinam, dentro da faixa representada. O sinal final é contínuo, mesmo que a tela mostre pontos separados. [R3](#r3)

Alguns desenhos mostram cada valor mantido até o seguinte, formando degraus. Isso pode representar uma etapa de um modelo de conversor. Não descreve obrigatoriamente a saída analógica pronta para ouvir. Em arquiteturas reais, pode haver aumento de taxa, filtros digitais e circuitos analógicos antes dessa saída. O PCM5102A é um exemplo documentado de DAC de áudio com funções integradas. [R4](#r4)

Também é preciso uma ligação de saída apropriada. Produzir uma tensão analógica não significa que o chip ou a saída de linha possa mover qualquer alto-falante. Os estágios posteriores completam a reprodução, como foi mostrado em [BTS-003](../BTS-003/article.md).

## Para quem quer ir mais fundo

No modelo de amostras ideais, os instantes de saída são separados por `T = 1/fs`. A 48.000 amostras por segundo, o intervalo é aproximadamente 20,83 microssegundos (µs). Um microssegundo é a milionésima parte de um segundo. Esse é o intervalo entre amostras dessa representação, não a latência total do ADC, do DAC ou da interface.

O conversor pode produzir internamente mais valores do que a sequência final precisa. Para passar a uma taxa menor preservando a faixa desejada, filtra o sinal e reduz a quantidade de amostras: essa operação é a **decimação**. No sentido contrário, pode calcular valores intermediários e trabalhar com uma sequência mais densa: é a **interpolação**. Essas passagens ajudam a distribuir a filtragem entre cálculos e circuitos, em vez de exigir todo o trabalho de uma única etapa. [R5](#r5)

Os filtros têm uma resposta que se estende ao longo do tempo. Por isso, conversão não deve ser tratada como uma passagem sem duração. Atraso, resposta em frequência, ruído e distorção precisam ser especificados nas condições do projeto. O intervalo de 20,83 µs, sozinho, não revela nenhum desses resultados completos.

A quantidade de bits aceita por uma conexão também não prova quantos bits de informação útil saem do circuito. O ruído analógico e os erros reais limitam a conversão. O próximo artigo separa a possibilidade matemática da amostragem das limitações físicas dessa implementação.

## Próximos conteúdos

[Anterior: como funciona um pré-amplificador?](../BTS-004/article.md) · [Próximo: entendendo a amostragem digital](../BTS-006/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Steven W. Smith. [The Scientist and Engineer’s Guide to DSP — Quantization](https://www.dspguide.com/ch3/1.htm). Capítulo 3: separação conceitual de amostragem e quantização.

### R2

Texas Instruments. [PCM1808 datasheet, Rev. B](https://www.ti.com/lit/ds/symlink/pcm1808.pdf). Diagrama funcional, sobreamostragem e filtro de decimação. Exemplo de arquitetura, sem generalizar seus parâmetros a outros ADCs.

### R3

Steven W. Smith. [Digital-to-Analog Conversion](https://www.dspguide.com/ch3/3.htm). Reconstrução e filtragem. Modelos ideais não representam toda saída de um DAC real.

### R4

Texas Instruments. [PCM510xA datasheet, Rev. C](https://www.ti.com/lit/ds/symlink/pcm5102a.pdf). Funções integradas do DAC de áudio e condições de saída; não é recomendação de componente.

### R5

Steven W. Smith. [Multirate Data Conversion](https://www.dspguide.com/ch3/6.htm). Conversão em múltiplas taxas, filtragem, interpolação e decimação. O tempo numérico do artigo é calculado.
