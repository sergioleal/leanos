# 44,1, 48, 96 ou 192 kHz?

> O que muda ao escolher uma taxa de amostragem maior para a mesma gravação?

<!-- BTS-007; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você muda o projeto de 48 para 96 kHz e o computador passa a trabalhar mais. A guitarra continua fazendo as mesmas notas. O que dobrou foi a quantidade de amostras que o sistema precisa tratar por segundo, não a frequência da música.

Na tela, a mudança cabe num menu. No sistema, ela abre várias perguntas: que frequências podem ser representadas, quantos valores precisam ser calculados e com que frequência o próximo grupo deve ficar pronto? O mesmo ajuste mexe em mais de uma parte da gravação.

## A faixa que a taxa permite representar

Em [BTS-006](../BTS-006/article.md), vimos que a taxa precisa ser suficiente para a faixa de frequências desejada. A metade de 44,1 kHz é 22,05 kHz; a de 48 kHz, 24 kHz. Em 96 e 192 kHz, esses limites sobem para 48 e 96 kHz. São fronteiras do modelo de amostragem, não promessas de que o ouvido ou a cadeia inteira aproveite toda essa faixa.

Uma nota que já estava adequadamente representada não ganha uma nova execução ao duplicar a taxa. A reconstrução não depende de ter um desenho visualmente mais cheio de pontos. Por outro lado, a implementação dos filtros e do processamento pode mudar com a taxa. São questões de projeto que precisam ser avaliadas separadamente. [R1](#r1)

Imagine uma execução guardada em 48 kHz. Se você mandar consumir os mesmos números a 96 kHz, ela termina na metade do tempo e fica mais aguda: é uma mudança de velocidade, não uma conversão que preserva a música. Para manter duração e altura ao mudar a taxa, o sistema calcula outra sequência, com a filtragem apropriada. [R2](#r2)

## O processamento recebe mais trabalho e outros limites

Se um algoritmo realiza o mesmo conjunto de operações por amostra, dobrar a quantidade de amostras dobra essa parcela do trabalho por segundo. Mas uma DAW não é feita de uma única parcela: existem custos fixos, mudanças de configuração, acesso à memória e efeitos que alteram o próprio algoritmo conforme a taxa.

É por isso que “96 kHz custa exatamente duas vezes a CPU” não é uma medição universal. A conta descreve uma hipótese sobre o algoritmo; o desempenho do conjunto precisa de condições e observação próprias.

```mermaid
flowchart TD
    T["Taxa de amostragem"] --> B["Faixa representável"]
    T --> N["Amostras por segundo"]
    N --> C["Dados e operações"]
    T --> P["Tempo de um bloco fixo"]
    C --> S["Exigência sobre o sistema"]
    P --> S
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** são relações a considerar, não uma curva medida de desempenho. O tempo do bloco depende também de quantas amostras ele contém, e o custo depende do algoritmo e da arquitetura.

Um drive digital pode criar frequências que não existiam na entrada. Algumas podem ultrapassar o limite da taxa em uso e sofrer aliasing. Trabalhar temporariamente numa taxa maior, filtrar e voltar é uma estratégia de **oversampling**, ou sobreamostragem. O plugin pode fazer isso internamente sem exigir que todo o projeto use a mesma taxa maior. A documentação de uma implementação de oversampling descreve esse percurso de aumentar a taxa, processar e voltar. [R4](#r4)

Esse trabalho pode já estar acontecendo dentro do drive. Aumentar a taxa do projeto inteiro talvez repita parte da solução, talvez mude outra condição, ou faça pouca diferença naquela mistura. Para ouvir o efeito da escolha, precisamos saber qual processamento mudou junto, em vez de esperar uma melhora obrigatória do número maior.

## Um bloco menor em tempo não é o sistema inteiro

Um grupo de 128 amostras representa aproximadamente 2,67 ms a 48 kHz. A 96 kHz, as mesmas 128 representam cerca de 1,33 ms. É o cálculo `N/fs`: o número de amostras ficou igual, mas elas chegam duas vezes mais depressa.

O computador também precisa concluir o trabalho correspondente em intervalos menores. E a latência completa pode incluir outras filas, conversão, transporte e efeitos. Diminuir uma parcela não permite prever sozinho o resultado de ida e volta.

Se o objetivo é responder melhor ao tocar, compare percursos equivalentes e a estabilidade sob a carga necessária. Se o objetivo é entregar arquivos numa taxa definida pelo projeto, essa exigência também faz parte da escolha. Uma única especificação não resolve os dois problemas.

## Para quem quer ir mais fundo

A tabela mantém 128 amostras por bloco e supõe áudio PCM estéreo de 24 bits: uma representação que guarda valores de amplitude das amostras, aqui sem compressão e com três bytes por amostra de cada canal. São cálculos, sem cabeçalho do arquivo ou sobrecusto de transporte.

| Taxa | Limite de Nyquist | Tempo de 128 amostras | Dados em um minuto |
| --- | --- | --- | --- |
| 44,1 kHz | 22,05 kHz | 2,90 ms | 15,876 MB |
| 48 kHz | 24 kHz | 2,67 ms | 17,280 MB |
| 96 kHz | 48 kHz | 1,33 ms | 34,560 MB |
| 192 kHz | 96 kHz | 0,67 ms | 69,120 MB |

A conta acompanha o que estamos guardando: amostras por segundo, vezes canais, vezes bytes de cada amostra, vezes duração. Isso dá `fs × canais × (bits/8) × segundos`; MB é um milhão de bytes. Se o formato reserva quatro bytes para cada valor de 24 bits, o espaço ocupado aumenta. O protocolo usado para levar esses dados ainda pode acrescentar suas próprias informações.

Conversores também podem usar sobreamostragem interna, mesmo com a taxa do arquivo em 44,1 ou 48 kHz. Taxa de projeto, taxa interna do conversor e taxa interna de um plugin não são necessariamente iguais. A arquitetura sigma-delta oferece um exemplo de filtragem e taxas internas; seus parâmetros não devem ser transferidos automaticamente para qualquer interface. [R3](#r3)

## Próximos conteúdos

[Anterior: entendendo a amostragem digital](../BTS-006/article.md) · [Próximo: 16, 24 ou 32 bits?](../BTS-008/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Walt Kester / Analog Devices. [MT-002: What the Nyquist Criterion Means to Your Sampled Data System Design](https://www.analog.com/media/en/training-seminars/tutorials/MT-002.pdf). Banda, taxa e filtragem. Não utilizado como prova de superioridade audível de uma taxa.

### R2

Steven W. Smith. [Multirate Data Conversion](https://www.dspguide.com/ch3/6.htm). Filtragem e mudança de taxa. As relações de dados, duração e bloco foram calculadas pela Academy.

### R3

Walt Kester / Analog Devices. [MT-022: ADC Architectures III, Sigma-Delta ADC Basics](https://www.analog.com/media/en/training-seminars/tutorials/MT-022.pdf). Sobreamostragem, redução de taxa e filtros internos. A discussão de custo por amostra é uma hipótese de algoritmo, não benchmark.

### R4

JUCE. [dsp::Oversampling](https://docs.juce.com/master/classjuce_1_1dsp_1_1Oversampling.html). Aumento de taxa, processamento não linear, filtros e retorno à taxa original. Consultada a documentação vigente em 2026-12-08; não é benchmark ou recomendação de framework.
