# O que é oversampling?

> Por que uma distorção pode calcular o áudio numa taxa maior que a da sessão?

<!-- BTS-051; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Você liga uma distorção digital e ela cria brilho, aspereza e novas frequências. Parte dessa transformação é o efeito desejado. O problema começa quando o cálculo produz frequências altas demais para a taxa em que está trabalhando: elas podem reaparecer como frequências mais baixas, misturadas ao resultado.

Esse reaparecimento é o aliasing. Depois que uma frequência indesejada caiu sobre outra região do áudio, um filtro não consegue simplesmente reconhecer qual parcela veio dela. O cuidado precisa acontecer antes dessa sobreposição. A relação entre amostragem e frequências distinguíveis foi apresentada em [BTS-006](../../season-01/BTS-006/article.md). [R1](#r1)

## Dar espaço para o que o efeito vai criar

Oversampling, nesse contexto, faz uma parte do processamento trabalhar com mais amostras por segundo do que o host entrega. O áudio é convertido para a taxa maior, passa pelo efeito e depois retorna à taxa da sessão.

O aumento da taxa precisa de interpolação: calcular uma sequência mais densa que represente o sinal de entrada. Não basta repetir números e supor que o trabalho terminou. Na volta, um filtro reduz as frequências que não caberiam na taxa menor antes de descartar as amostras excedentes. Essa organização de subida, processamento e descida aparece em implementações como a do JUCE. [R2](#r2)

```mermaid
flowchart TD
    I["Entrada a 48 kHz"] --> U["Interpolar para 192 kHz"]
    U --> N["Processamento não linear"]
    N --> F["Filtrar antes da redução"]
    F --> D["Saída a 48 kHz"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Exemplo conceitual de oversampling 4×:** taxas ilustrativas. O host permanece em 48 kHz; os filtros reais têm limites de projeto.

## Uma frequência no lugar errado

Considere um tom puro de 18 kHz passando por uma transformação cúbica ideal, que eleva cada valor ao cubo. Além da frequência original, essa operação produz uma contribuição em 54 kHz, três vezes 18 kHz.

Numa sequência a 48 kHz, essa contribuição de 54 kHz tem as mesmas amostras de uma oscilação em 6 kHz: a diferença é 54 − 48. Ela aparece dentro da faixa audível, muito abaixo do que a operação criou originalmente. É um cálculo ilustrativo com um tom puro, não uma previsão do som de qualquer guitarra ou pedal.

A 192 kHz, o limite de Nyquist, metade da taxa de amostragem, é 96 kHz. A contribuição em 54 kHz cabe nessa etapa e pode ser atenuada pelo filtro antes de voltar a 48 kHz. O espaço adicional permitiu tratar aquela frequência antes que ela se sobrepusesse à região desejada.

## O que o botão não promete

Quatro vezes mais amostras aumenta o trabalho na etapa processada, mas não determina um consumo total exatamente quatro vezes maior: há filtros, controles e outras partes do plugin. Esses filtros também podem introduzir atraso e mudanças de fase, conforme o desenho escolhido. [R2](#r2)

Oversampling tampouco recupera frequências que a gravação original não capturou. Ele cria uma representação intermediária para o trabalho do efeito. O benefício possível está em como esse trabalho se comporta, especialmente ao gerar novas frequências, e não em reescrever o passado da conversão.

## Para quem quer ir mais fundo

O exemplo cúbico tem uma contribuição adicional bem definida. Outras não linearidades podem gerar muitas ordens de harmônicos, algumas ainda acima do limite da taxa interna. Subir a taxa não elimina qualquer aliasing em qualquer condição.

A resposta dos filtros, a intensidade da transformação e a taxa interna participam do resultado. A opção disponível num plugin é uma escolha concreta de projeto, com compromissos de custo e tempo. Comparar modos exige controlar essas condições e o nível; o número no seletor, sozinho, não é uma medida de qualidade sonora.

## Próximos conteúdos

[Anterior: Neural Amp Modeler](../BTS-050/article.md) · [Próximo: processamento multitaxa](../BTS-052/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Exemplo espectral calculado; nenhum teste de plugin.

### R1

Steven W. Smith. [ADC and DAC — capítulo 3](https://www.dspguide.com/CH3.PDF). Amostragem, reconstrução e aliasing.

### R2

JUCE. [Oversampling](https://docs.juce.com/master/classjuce_1_1dsp_1_1Oversampling.html). Etapas, filtros e latência de uma implementação.
