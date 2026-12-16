# Como medir a qualidade de uma interface?

> O que as medições revelam sobre uma interface e quais condições tornam a comparação válida?

<!-- BTS-010; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Gravar uma voz muito baixa e alimentar os fones de quem toca bateria cobram coisas diferentes da interface. No primeiro caso, você quer ouvir a voz sem levantar demais o sopro. No segundo, precisa que a saída entregue o necessário àquele fone sem distorcer. Uma ficha cheia de números só ajuda quando conseguimos ligar cada medida a uma pergunta dessas.

É por isso que a entrada de microfone, a de linha e a saída de fones não cabem num único teste. Antes de procurar o melhor número, escolha o que você quer descobrir e em que parte do caminho.

## O que acontece com um sinal conhecido?

Imagine enviar uma senoide conhecida a uma entrada adequada e observar a saída. Num caminho linear que mantém o mesmo comportamento, depois da resposta inicial o tom conservaria sua frequência, com a mudança de nível e fase correspondente. No sistema real, procuramos também o que apareceu junto: ruído e novas frequências.

Ao analisar as frequências, procuramos o tom enviado e aquilo que apareceu junto. Parte do acréscimo pode estar em duas, três ou mais vezes a frequência de base: os harmônicos de [BTS-A02](../../season-00/BTS-A02/article.md). A medida chamada **THD**, distorção harmônica total, compara uma combinação dessas parcelas com a referência escolhida. É uma pergunta sobre os harmônicos; o sopro pode exigir outra conta. [R1](#r1)

Para examinar também o ruído, entra a **THD+N**. Num método comum, retiramos o tom de teste e observamos o restante dentro da faixa medida. É parecido com tirar a fonte principal de uma mistura para ouvir o que ficou, mas aqui a separação é feita por análise e filtragem. O resultado ainda depende da faixa escolhida e do nível: ampliar a banda pode incluir mais ruído, e aumentar a entrada pode mudar a distorção. [R1](#r1)

```mermaid
flowchart TD
    G["Fonte analógica de teste"] --> I["Entrada e conversão em teste"]
    I --> A["Análise dos dados"]
    A --> F["Tom e resposta em frequência"]
    A --> R["Harmônicos e ruído residual"]
    C["Nível, ganho, banda e carga"] -. "condições" .-> I
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    class G analogico;
    linkStyle default stroke:#B8B8B4,stroke-width:2px;
    linkStyle 0 stroke:#FF5A00;
    linkStyle 1 stroke:#55C8E8;
```

**Esquema conceitual:** este recorte mostra uma entrada analógica e a análise após a conversão. Testar uma saída ou uma conexão digital exige outro recorte e instrumentação adequada. As condições fazem parte do resultado. O desenho não é uma instrução de conectar uma saída de potência à entrada da interface, nem representa um ensaio realizado pela Academy.

A **SINAD** também relaciona sinal, ruído e distorção, mas costuma apresentar a razão no outro sentido: quanto sinal há em relação ao residual. Nessa convenção, maior é melhor. Já uma THD+N pode dizer quanto residual há em relação ao sinal, em porcentagem ou decibels. A sensação de números “ao contrário” vem da pergunta matemática, não de dois aparelhos mudando de comportamento. A definição usada precisa acompanhar a comparação. [R2](#r2)

## O ruído precisa de uma referência

Para a voz baixa, outra pergunta importa: quanto ela se destaca do sopro? A **SNR**, relação sinal-ruído, compara um sinal de referência com o ruído medido. Já a **faixa dinâmica** procura caracterizar o espaço entre uma condição de nível alto e o limite inferior definido pelo teste. Para chegar a esse número, o método pode usar sinal pequeno, ponderação e procedimentos próprios. São perguntas próximas, mas é preciso conhecer como cada uma foi respondida. [R1](#r1)

Na entrada de microfone, há ainda a pergunta: quanto do ruído observado vem do pré, depois de considerar seu ganho? O **EIN**, ruído equivalente de entrada, ajuda nessa comparação. Mas ganho, resistência da fonte, banda e ponderação precisam ser conhecidos. Dois números de EIN sem essas condições podem parecer comparáveis e não ser. O mecanismo foi explicado em [BTS-004](../BTS-004/article.md).

A ponderação dá pesos diferentes às frequências medidas. Uma especificação com ponderação A e outra sem ponderação não formam, só pelos valores, uma disputa justa. A resistência usada para representar a fonte também participa do ruído; medir uma entrada em curto não equivale a todas as condições de um microfone.

## A resposta também muda com frequência e carga

Uma medição com um tom em uma frequência não descreve toda a banda. A **resposta em frequência** mostra como o nível varia ao percorrer frequências, sob condições definidas. A faixa e a tolerância precisam aparecer juntas: escrever apenas “20 Hz a 20 kHz” não diz quão uniforme foi a resposta.

Na saída de fones, a carga conectada pode mudar o que o circuito consegue entregar. Potência, nível máximo e distorção precisam ser interpretados para aquela carga. Uma ficha real pode listar condições diferentes para entradas de microfone, instrumento, linha e saída de fones; a documentação da Scarlett 2i2 é um exemplo dessa separação, não uma classificação de marcas. [R3](#r3)

Se um teste envia a saída da interface de volta à sua entrada, o resultado reúne DAC, saída analógica, ligação, entrada e ADC. Um **loopback** é útil, mas não permite atribuir todo ruído ou distorção ao pré ou ao conversor de entrada isoladamente. O equipamento de medição também pode limitar o resultado.

## Para quem quer ir mais fundo

Num exemplo hipotético, um sinal de 1 V RMS e um residual combinado de 10 µV RMS dão uma relação residual/sinal de `0,00001`. Em porcentagem, são 0,001%; em decibels, `20 log10(0,00001) = −100 dB`. A relação sinal/residual é o inverso e dá +100 dB. Os sinais opostos vêm da escolha da razão, não de dois desempenhos físicos diferentes.

No exemplo, trocar o sentido da razão trocou o sinal em decibels porque mantivemos o mesmo sinal e o mesmo residual. Para fazer isso com duas especificações reais, confira se referência, banda e filtros também coincidem. Se uma medida incluiu ruído e a outra apenas harmônicos, você não está mais virando a mesma fração de cabeça para baixo. [R2](#r2)

Uma comparação reproduzível registra caminho, conexões, taxa, ganho, nível e frequência do teste, carga, banda, ponderação e instrumento usado. Se for um ensaio de estabilidade ou latência, precisa também do percurso e das condições computacionais pertinentes. Isso não foi medido neste artigo.

Ruído e distorção, capacidade de saída, latência e estabilidade descrevem aspectos diferentes. Uma interface pode ter bom desempenho numa medida e falhar na condição de uso necessária ao músico. A avaliação precisa manter visível qual pergunta cada resultado respondeu, sem transformar uma medição isolada numa promessa sobre toda gravação.

## Próximos conteúdos

[Anterior: o relógio do áudio digital](../BTS-009/article.md) · [Rever o fluxo de uma gravação](../BTS-001/article.md) · [Temporada 1](../README.md)

A [Temporada 2](../../season-02/README.md) começa com [Como funciona o áudio USB?](../../season-02/BTS-011/article.md).

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf). THD, THD+N, SNR, EIN, faixa dinâmica, banda e condições de teste. Não adotadas recomendações comerciais ou uma ponderação universal.

### R2

Walt Kester / Analog Devices. [MT-003: Understand SINAD, ENOB, SNR, THD, THD+N and SFDR](https://www.analog.com/media/en/training-seminars/tutorials/MT-003.pdf). Definições e relações sob condições iguais. Convenções de razão e banda precisam ser verificadas, especialmente ao comparar ADCs e especificações de áudio.

### R3

Focusrite. [Scarlett 2i2 4th Gen Specifications](https://userguides.focusrite.com/hc/en-gb/articles/19640392541202-Scarlett-2i2-4th-Gen-Specifications). Exemplo de especificações separadas por entrada e saída, com condições de ganho, nível, carga e ponderação. Sem ranking ou recomendação de compra.
