# Por que alguns plugins adicionam latência?

> O que um efeito está esperando quando a CPU ainda parece ter folga?

<!-- BTS-054; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Um limitador recebe uma batida e precisa impedir que o pico passe de um limite. Se puder conhecer um pequeno trecho antes de deixá-lo sair, pode preparar a redução de ganho antes do pico. Mas esse conhecimento tem um preço: segurar o áudio enquanto o trecho seguinte chega.

Essa espera é chamada de lookahead. Uma CPU mais rápida pode calcular a decisão em menos tempo; não pode receber antes a próxima palhetada de uma apresentação ao vivo. O áudio futuro ainda precisa ser tocado.

## Esperar para decidir

Uma forma de organizar o lookahead é atrasar o caminho sonoro enquanto o detector examina o sinal mais adiante. O controle passa a ter uma vantagem temporal sobre o áudio que vai modificar. O manual do Pro-C 2 descreve esse recurso em uma implementação de compressor. [R1](#r1)

```mermaid
flowchart TD
    I["Áudio recebido"] --> A["Guardar áudio por um intervalo"]
    I --> D["Detector examina o trecho adiante"]
    A --> G["Aplicar ganho ao áudio guardado"]
    D --> G
    G --> O["Saída com espera do algoritmo"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual de lookahead:** o detector ganha antecedência em relação ao caminho guardado. Não são tempos medidos de um produto.

Uma espera de 256 amostras a 48 kHz equivale a aproximadamente 5,33 ms. Esse número hipotético descreve apenas aquela espera. Conversão, driver, buffers e outros estágios continuam fazendo parte do caminho completo até o ouvido.

## Outros motivos para guardar áudio

Alguns filtros de fase linear usam uma resposta simétrica cuja organização causal envolve atraso comum. O exemplo de 63 coeficientes em [BTS-044](../BTS-044/article.md) mostra essa relação. A sigla FIR sozinha não informa a latência de um plugin inteiro.

Processamentos que analisam ou transformam janelas de áudio também podem precisar reunir dados. Uma FFT é uma maneira de representar um trecho por suas frequências. A espera depende de como o algoritmo reúne e utiliza os trechos; não existe uma regra única dizendo que qualquer uso de FFT atrasa exatamente o tamanho de sua transformada.

Na convolução, é possível dividir a resposta em partes e organizar o trabalho de formas diferentes. A documentação do JUCE oferece versões com latência zero declarada e com latência fixa, dentro daquela implementação. [R2](#r2) Isso impede deduzir a demora de uma IR apenas por sua duração ou pela presença da palavra FFT.

Filtros de oversampling também podem acrescentar atraso. O valor e a forma de compensá-lo dependem do projeto, inclusive de como tratar um atraso que não é inteiro na taxa do host. [R3](#r3)

## O que o host consegue compensar

O plugin pode informar ao host o atraso que introduz. A interface AudioProcessor do JUCE, por exemplo, prevê essa informação em amostras. [R4](#r4) Com os valores corretos e suporte ao roteamento, o host pode atrasar outros caminhos para que se encontrem alinhados. [R5](#r5)

Se um ramo demora 128 amostras e o outro não acrescenta espera, o host pode guardar o mais rápido por 128 amostras antes da soma. A 48 kHz, são cerca de 2,67 ms nesse exemplo. A compensação igualou a chegada; não fez o ramo lento terminar antes.

Na reprodução de arquivos já gravados, o host também pode organizar leituras antecipadas. Para a guitarra que está sendo tocada agora, não existe arquivo com a nota futura. O monitoramento ao vivo continua sujeito às esperas de seu caminho.

## Para quem quer ir mais fundo

Tempo gasto calculando e latência declarada são medidas diferentes. Um efeito pode fazer muitas operações com as amostras já recebidas e ainda não impor um atraso adicional fixo. Se perder o prazo de entrega, pode provocar falhas de continuidade, sem que isso se converta numa nova declaração estável de latência.

Da mesma forma, declarar zero amostras de latência adicional não torna instantâneo todo o trajeto físico. Ao interpretar um número, precisamos saber a que ele se refere: algoritmo, relato do host ou ida e volta efetivamente medida. Essa separação foi construída na [Temporada 3](../../season-03/README.md).

## Próximos conteúdos

[Anterior: cadeias seriais e paralelas](../BTS-053/article.md) · [Rever o funcionamento de um plugin](../BTS-041/article.md) · [Temporada 5](../README.md)

A [Temporada 6](../../season-06/README.md) começa com [Como testar uma interface de áudio?](../../season-06/BTS-055/article.md).

## Referências

Consulta: **2026-12-09**. Tempos calculados em exemplos; nenhuma latência foi medida pela Academy.

### R1

FabFilter. [Pro-C 2 — manual](https://www.fabfilter.com/downloads/pdf/help/ffproc2-manual.pdf). Lookahead como exemplo de implementação.

### R2

JUCE. [Convolution](https://docs.juce.com/master/classjuce_1_1dsp_1_1Convolution.html). Particionamento e opções de latência.

### R3

JUCE. [Oversampling](https://docs.juce.com/master/classjuce_1_1dsp_1_1Oversampling.html). Latência dos filtros e tratamento do atraso fracionário.

### R4

JUCE. [AudioProcessor](https://docs.juce.com/master/classjuce_1_1AudioProcessor.html). Comunicação da latência ao host.

### R5

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Compensação e limites no monitoramento ao vivo.
