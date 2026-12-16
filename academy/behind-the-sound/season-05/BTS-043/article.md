# Como funciona um Noise Gate?

> Por que o chiado some entre as frases, mas pode continuar debaixo da guitarra?

<!-- BTS-043; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

A última nota vai sumindo. Por um instante, o chiado que ela escondia fica mais fácil de ouvir. Então o gate fecha e tudo fica quieto. Se ele fechar cedo demais, leva embora o final da nota junto com o ruído.

O gate decide quando atenuar um caminho de áudio observando o nível de um sinal. Ele não reconhece, por si só, qual parte é música e qual parte é chiado. Essa diferença explica tanto sua utilidade nas pausas quanto o cuidado necessário com notas suaves.

## Uma porta que acompanha a execução

A comparação com uma porta ajuda: acima de certo nível, o som pode passar com pouca ou nenhuma atenuação; abaixo, o caminho é reduzido. Esse ponto de decisão é o limiar, ou threshold. Em um gate real, porém, abrir e fechar pode ser gradual. A quantidade máxima de redução também pode ser limitada pelo controle de range. Não é obrigatório chegar ao silêncio absoluto. [R1](#r1)

Imagine tocar primeiro um acorde forte e depois uma nota muito leve. Os dois são música, mas um limiar alto pode deixar passar o acorde e começar a fechar na nota leve. Baixar o limiar permite a passagem dela; se o ruído estiver perto desse nível, ele também pode manter o gate aberto.

O chiado que acompanha uma nota forte continua atravessando o caminho aberto. O gate não separou os dois: aplicou a mesma redução ao áudio que passa por ali. O problema do ruído durante a execução pede outra investigação, retomada em [Ruído e interferência](../../season-00/BTS-A10/article.md).

```mermaid
flowchart TD
    I["Áudio de entrada"] --> G["Ganho variável"]
    I --> D["Detector acompanha o nível"]
    D --> C["Limiar e tempos de abertura"]
    C --> G
    G --> O["Áudio de saída"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** uma cópia do sinal orienta o controle de ganho. O detector não é um filtro que retira apenas o ruído da saída.

## O começo e o fim da nota

O detector precisa acompanhar a força do sinal sem tratar cada oscilação da corda como uma nova abertura. Ele produz uma medida que sobe e desce com a execução: a envoltória de nível. A partir dela, o gate muda o ganho.

Attack controla a rapidez de abertura. Uma abertura lenta pode suavizar ou perder parte da palhetada. Release controla o fechamento: se for muito rápido para aquela frase, o final da nota pode desaparecer de modo abrupto. Alguns gates oferecem hold, um tempo de permanência antes de iniciar o fechamento. Esses controles interagem com a detecção e variam entre projetos. [R1](#r1)

Perto do limiar, pequenas oscilações podem fazer o gate abrir e fechar repetidamente. Uma solução é abrir em um nível e fechar em outro um pouco menor. Depois de aberto, ele tolera alguma queda antes de fechar. Essa diferença recebe o nome de histerese; o comportamento aparece documentado no Pro-G, usado aqui como exemplo de implementação. [R1](#r1)

## Para quem quer ir mais fundo

O sinal ouvido pelo detector é o sidechain. Ele pode vir da própria entrada, passar por um filtro ou chegar de outra fonte, quando o plugin e o host oferecem isso. Filtrar graves no detector muda aquilo a que o gate responde; não significa necessariamente retirar graves do áudio que o público escuta.

Separar observação e ação permite entender situações como um bumbo abrindo um gate em outra pista. O bumbo dá o comando; a outra pista recebe a alteração de ganho. As funções de áudio e controle também podem ser organizadas de maneiras diferentes entre plugins. [R2](#r2)

Na guitarra, preservar o silêncio de uma pausa seca e preservar um acorde que decai lentamente são objetivos distintos. A escuta do final da nota revela essa escolha melhor do que procurar uma regulagem universal.

## Próximos conteúdos

[Anterior: formatos de plugins](../BTS-042/article.md) · [Próximo: equalizador](../BTS-044/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Comportamentos descritos, sem regulagem prescrita ou teste executado.

### R1

FabFilter. [Pro-G — manual](https://www.fabfilter.com/downloads/pdf/help/ffprog-manual.pdf). Limiar, range, histerese, tempos e sidechain; exemplo específico, sem recomendação de produto.

### R2

LV2. [Apresentação do padrão](https://lv2plug.in/). Distinção e integração de processamento de áudio e controle.
