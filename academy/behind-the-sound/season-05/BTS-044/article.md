# Como funciona um equalizador?

> Como um cálculo consegue mudar o corpo ou o brilho de uma nota?

<!-- BTS-044; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Ao aumentar os agudos de uma guitarra, você pode perceber melhor o contato da palheta com a corda. A nota continua reconhecível, mas parte do que compõe seu som ganhou destaque. Um equalizador altera esse equilíbrio: algumas faixas ficam mais fortes ou mais fracas em relação às outras.

Ele não precisa separar o áudio em uma coleção de notas para fazer isso. Pode chegar ao resultado combinando a amostra atual com uma memória do que veio antes.

## Misturar um som com seu passado

Considere uma operação simples: calcular a média entre a amostra atual e a anterior. Quando o sinal muda devagar, os dois valores tendem a se parecer, e a média continua próxima deles. Quando alterna muito depressa entre valores positivos e negativos, um pode compensar parte do outro. A média fica menor.

Essa operação favorece as variações mais lentas e reduz as mais rápidas. É um filtro simples que atenua frequências altas. A explicação não exige que o computador reconheça um prato ou uma guitarra; ele aplica a mesma regra aos números. Combinações mais elaboradas permitem criar outras curvas. [R1](#r1)

```mermaid
flowchart TD
    I["Amostra atual"] --> S["Combinar com pesos escolhidos"]
    M["Memória de amostras anteriores"] --> S
    S --> O["Saída filtrada"]
    C["Controles definem os pesos"] --> S
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Modelo conceitual de um filtro FIR:** a combinação usa um conjunto finito de amostras da entrada. Outros filtros também reutilizam saídas anteriores.

## O que os botões escolhem

Em uma banda paramétrica, a frequência indica a região central da mudança. O ganho escolhe quanto reforçar ou atenuar. A largura determina quanto da vizinhança participa. Um ajuste estreito pode atuar sobre uma ressonância específica; um ajuste amplo muda o equilíbrio de uma região maior.

É comum encontrar Q como controle de largura. Em muitas bandas, Q maior corresponde a uma atuação mais estreita, mas a relação exata depende do desenho e das convenções do equalizador. A curva apresentada pelo plugin ajuda a ler aquela implementação; não é preciso decorar números para compreender o que está sendo selecionado.

Por trás dos botões, o programa recalcula os pesos, chamados coeficientes, que definem seu filtro. Há projetos que combinam uma quantidade finita de valores da entrada: FIR. Outros também reaproveitam resultados anteriores, fazendo uma alteração continuar a influenciar os cálculos seguintes: IIR. [R2](#r2)

## O tempo também participa

Duas curvas de ganho parecidas não garantem a mesma relação temporal entre as partes do sinal. Filtros também podem mudar como oscilações de diferentes frequências se alinham. Essa relação é chamada de fase. Ela merece atenção especial ao misturar o áudio filtrado com uma cópia sem o mesmo filtro.

Pense no começo de um acorde, com partes graves e agudas acontecendo juntas. Além de mudar o peso de cada região, um filtro pode alterar a relação temporal entre elas. Num filtro de fase linear, essa relação, na região considerada, corresponde a um atraso comum: o filtro não desloca cada região por um intervalo diferente. Para realizar certos projetos assim, é preciso guardar áudio. Uma mudança brusca, como a palhetada, também pode ganhar uma oscilação distribuída ao redor de seu começo. A curva de ganho, sozinha, não mostra esse comportamento. [R3](#r3)

## Para quem quer ir mais fundo

O atraso de grupo descreve como o filtro desloca a envoltória de variações numa região de frequências. Um FIR simétrico de 63 coeficientes tem atraso de grupo de 31 amostras nas regiões em que sua resposta está definida e não é nula. A 48 kHz, isso equivale a aproximadamente 0,646 ms: 31 dividido por 48.000. Esse é um exemplo calculado, não uma medição de plugin.

A sigla FIR, por si só, não garante fase linear; a simetria do exemplo importa. IIR também não garante ausência de qualquer espera numa implementação completa. Guardar essas condições evita transformar duas famílias de filtros em rótulos de qualidade. A escolha do projeto envolve a curva desejada, o comportamento temporal e o trabalho necessário para calculá-lo.

## Próximos conteúdos

[Anterior: noise gate](../BTS-043/article.md) · [Próximo: compressor](../BTS-045/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Média e atraso são modelos calculados, sem medição.

### R1

Steven W. Smith. [Moving Average Filters — capítulo 15](https://www.dspguide.com/CH15.PDF). Combinação de amostras e efeito sobre a frequência.

### R2

Steven W. Smith. [Recursive Filters — capítulo 19](https://www.dspguide.com/CH19.PDF). Uso de entradas e saídas anteriores.

### R3

Steven W. Smith. [Fourier Transform Properties — capítulo 10](https://www.dspguide.com/CH10.PDF). Fase, simetria e deslocamento no tempo.
