# Entendendo a amostragem digital

> Como valores tomados em instantes separados podem representar um som contínuo?

<!-- BTS-006; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Quando você aproxima muito a forma de onda na DAW, aparecem pontos separados. Entre dois pontos, o desenho pode mostrar uma linha reta, uma curva ou degraus, conforme o programa. É tentador imaginar que o som real perdeu tudo o que havia ali no meio.

O desenho convida a pensar num jogo de ligar pontos. Só que a reconstrução tem uma informação que esse jogo costuma deixar de fora: quais tipos de curva podem existir naquele sinal. Ao limitar as frequências antes de guardar as amostras, tornamos possível distinguir uma curva que, sem essa condição, seria ambígua.

## Mais de uma curva pode passar pelos mesmos pontos

Marque alguns pontos num papel. Dá para passar uma curva suave por eles e também desenhar outra que faça várias voltas entre os mesmos pontos. Os valores marcados continuam iguais. Se alguém lhe entregar só essas marcas, falta uma regra para descobrir qual curva estava lá antes.

Na amostragem de áudio, acrescentamos uma condição importante: limitamos a faixa de frequências do sinal que será representado. Excluídas as oscilações rápidas demais, e com amostras ideais tomadas suficientemente depressa, a sequência permite determinar o sinal contínuo dessa faixa. É essa relação que sustenta o teorema da amostragem. [R1](#r1)

Para representar áudio desde as frequências mais baixas até um limite superior, precisamos de uma taxa maior que o dobro desse limite. A metade da taxa é chamada de **frequência de Nyquist**. A 48 kHz, ela é 24 kHz. Isso não significa que toda interface passe perfeitamente todas as frequências até exatamente 24 kHz: filtros reais precisam de uma faixa para fazer a transição.

Uma senoide de 1 kHz é um exemplo simples de oscilação regular. Em 48 kHz, há 48 amostras por ciclo. Uma de 10 kHz tem, em média, 4,8 amostras por ciclo. O desenho da segunda parece menos detalhado, mas, sob as condições do teorema, não é necessário encontrar dezenas de pontos em cada volta para representá-la. A reconstrução usa a sequência e a limitação de banda; não depende apenas de traçar segmentos retos. [R1](#r1)

## Quando uma frequência se faz passar por outra

Em certas filmagens, uma roda parece girar devagar ou para trás porque os quadros capturam posições que também combinam com outro movimento. No áudio, uma confusão de amostragem pode fazer uma frequência se passar por outra. Num exemplo ideal, 30 kHz chegando sem filtragem adequada a um amostrador de 48 kHz podem produzir os mesmos valores que 18 kHz, com a fase apropriada. Só olhando essas amostras, já não sabemos qual das duas estava na entrada. Esse é o **aliasing**. [R2](#r2)

O problema não é apenas perder um agudo que estava além da faixa desejada. Ele pode reaparecer dentro da faixa como outra frequência. Depois da amostragem, retirar 18 kHz também retiraria um eventual conteúdo legítimo naquela região: os dados não trazem uma etiqueta dizendo qual origem era a correta.

```mermaid
flowchart TD
    S["Sinal de entrada"] --> F["Filtro antialias"]
    F --> A["Amostragem adequada"]
    A --> R["Reconstrução da faixa prevista"]
    U["Exemplo: 30 kHz sem filtragem"] --> Q["Amostras a 48 kHz"]
    Q --> E["Pode aparecer como 18 kHz"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    classDef erro fill:#141416,stroke:#E05A5A,color:#F6F6F2;
    class S,F,U analogico;
    class E erro;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
    linkStyle 0,1,3 stroke:#FF5A00;
    linkStyle 4 stroke:#E05A5A;
```

**Esquema conceitual:** os caminhos comparam uma representação preparada e uma hipótese de falha. Os números ilustram a ambiguidade de um amostrador ideal; não são uma medição de interface nem afirmam que um ADC real deixe passar esse sinal.

O **filtro antialias** entra antes que a confusão seja registrada: reduz as frequências que não cabem naquela representação. Depois que origens diferentes viraram os mesmos valores, fica tarde para separá-las só pela sequência. Em conversores reais, esse trabalho pode ser dividido entre taxas internas e vários filtros, como explicado em [BTS-005](../BTS-005/article.md).

## O ataque não precisa esperar o próximo ponto do desenho

Se uma execução muda de posição no tempo por uma fração do intervalo entre amostras, os valores da sequência também mudam. A informação temporal não está apenas no número da amostra em que o programa desenhou um pico.

Por isso, o intervalo entre amostras não é uma grade obrigatória para a posição de todo evento reconstruído. Dentro da faixa representada, uma mudança temporal pode ser expressa pela relação entre vários valores. Isso não permite representar um ataque de largura infinitamente pequena: tal ataque exigiria frequências sem limite. [R3](#r3)

A imagem aproximada da DAW pode ajudar a editar, mas é preciso saber como ela foi desenhada antes de transformá-la numa descrição física do que sai do DAC.

## Para quem quer ir mais fundo

O exemplo do alias pode ser calculado por `48 − 30 = 18 kHz`, a frequência equivalente na primeira faixa de Nyquist. Para essa comparação, a fase também deve ser considerada. Usando cossenos ideais, as sequências `cos(2π × 30000 × n/48000)` e `cos(2π × 18000 × n/48000)` coincidem para n inteiro, que conta as amostras. A identidade mostra a ambiguidade sem precisar fazer um experimento.

Há uma armadilha no limite de exatamente duas amostras por ciclo. Dependendo do alinhamento, você pode observar uma senoide sempre onde ela cruza o zero: as marcas não revelam sua amplitude. Por isso usamos uma taxa maior que o dobro do limite da faixa, em vez de tratar `fs = 2B` como margem prática para qualquer sinal. fs é a taxa de amostragem; B, a maior frequência da faixa considerada.

O teorema ideal supõe valores exatos e um sinal limitado em banda. Um sistema real acrescenta quantização, ruído, filtros não ideais e erros de tempo. Essas limitações não tornam o teorema falso; mostram quais condições a engenharia precisa aproximar. A precisão dos valores será o assunto de [BTS-008](../BTS-008/article.md).

## Próximos conteúdos

[Anterior: como funcionam os conversores ADC e DAC?](../BTS-005/article.md) · [Próximo: 44,1, 48, 96 ou 192 kHz?](../BTS-007/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Steven W. Smith. [The Sampling Theorem](https://www.dspguide.com/ch3/2.htm). Capítulo 3: reconstrução, banda e exemplos de aliasing.

### R2

Walt Kester / Analog Devices. [MT-002: What the Nyquist Criterion Means to Your Sampled Data System Design](https://www.analog.com/media/en/training-seminars/tutorials/MT-002.pdf). Critério de amostragem e filtragem antialias. O exemplo de 30/48/18 kHz é calculado pela Academy.

### R3

Christopher Montgomery / Xiph.Org. [Digital Show and Tell — Bandlimitation and timing](https://wiki.xiph.org/Videos/Digital_Show_and_Tell). Seção de banda e precisão temporal. Não se confundem desenhos de amostras com a saída reconstruída.
