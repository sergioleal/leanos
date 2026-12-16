# Como funciona o Neural Amp Modeler?

> Como gravações ajudam um modelo a responder a uma frase que ele nunca ouviu?

<!-- BTS-050; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Um arquivo de modelo pode ser pequeno diante das gravações usadas para criá-lo. Ainda assim, quando você toca uma frase nova, ele produz uma saída. Não está procurando essa frase dentro de um catálogo de músicas gravadas: está calculando uma resposta a partir de relações ajustadas durante o treino.

O Neural Amp Modeler, ou NAM, é um projeto que oferece ferramentas para esse tipo de modelagem e para usar os modelos no processamento do áudio. O ponto de partida do treino inclui um sinal de entrada e a gravação correspondente depois de passar pelo equipamento. [R1](#r1)

## A mesma entrada, duas respostas

Imagine ter a gravação do sinal que entrou num amplificador e a do que saiu dele. O treinador apresenta a entrada a uma rede de cálculos, compara a previsão com a saída registrada e ajusta seus números internos para reduzir a diferença. Esses números são os parâmetros aprendidos, frequentemente chamados de pesos.

A rede neural é essa organização de operações ajustáveis. Suas operações representam uma transformação que depende do nível e, conforme a arquitetura, do passado recente do áudio. Assim, duas palhetadas de intensidades diferentes podem receber respostas diferentes, em vez de apenas versões mais altas ou mais baixas do mesmo som.

Treinar envolve repetir comparações e ajustes. Tocar com o modelo pronto é outra etapa: a inferência aplica os parâmetros aprendidos ao sinal recebido. Um arquivo .nam descreve a arquitetura, sua configuração e os pesos, além dos campos previstos pela versão do formato. A especificação também trata da taxa de amostragem. [R2](#r2)

```mermaid
flowchart TD
    I["Entrada gravada"] --> T["Treino compara e ajusta"]
    R["Saída gravada do equipamento"] --> T
    T --> M["Arquivo de modelo"]
    M --> P["Inferência no processador"]
    N["Nova frase tocada"] --> P
    P --> O["Saída calculada"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** treino usa gravações correspondentes; inferência usa o modelo pronto para responder a uma nova frase.

## O alinhamento faz diferença

Se a saída gravada estiver deslocada no tempo em relação à entrada, a comparação pode tratar o atraso da gravação como parte do problema a aprender. A documentação do treinador inclui uma etapa de alinhamento e descreve cuidados com os arquivos. [R3](#r3)

Os níveis também contam. A resposta de um amplificador saturando depende de quanto sinal recebe. Gravações com relações de nível mal descritas, ruído ou caminhos diferentes do pretendido podem limitar o que se aprende. O resultado precisa ser avaliado nas condições relevantes; reduzir um erro de treino não demonstra fidelidade para qualquer instrumento, regulagem ou intensidade.

Uma nova frase testa a capacidade de generalização: responder de maneira adequada a material que não foi usado nos ajustes. Isso não significa que o modelo passe a conhecer todas as possibilidades físicas do equipamento.

## O que vem junto da captura

Se o caminho gravado inclui caixa e microfone, essa resposta participa do alvo aprendido. Se termina antes deles, o modelo representa outro caminho. Acrescentar uma IR de caixa depois exige entender essa fronteira, para não aplicar de novo uma coloração já presente.

Um modelo de uma regulagem fixa também não ganha automaticamente controles equivalentes aos do amplificador original. Um botão de ganho antes do modelo muda o nível que chega a ele; isso pode ser musicalmente útil sem reproduzir a ação de todo controle interno do equipamento.

## Para quem quer ir mais fundo

A especificação .nam contempla arquiteturas distintas; não se deve atribuir uma única estrutura a todo arquivo. [R2](#r2) Uma rede recorrente guarda informações de cálculos anteriores para participar do próximo. Outra possibilidade é combinar um conjunto de amostras presentes e passadas em várias camadas de cálculo, como nas redes convolucionais causais estudadas para áudio. Nos dois casos, a história ajuda a determinar a saída atual. [R4](#r4)

Usar amostras passadas não obriga a esperar o mesmo intervalo no futuro. Já estavam disponíveis. Custo de inferência, espera do algoritmo e latência do caminho continuam sendo perguntas separadas. Da mesma forma, recursos usados para acelerar o treino não determinam, sozinhos, o hardware exigido para tocar com o modelo pronto.

## Próximos conteúdos

[Anterior: modelagem de amplificadores](../BTS-049/article.md) · [Próximo: oversampling](../BTS-051/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Pesquisa documental; nenhum modelo foi treinado ou comparado pela Academy.

### R1

Neural Amp Modeler. [Documentação do treinador](https://neural-amp-modeler.readthedocs.io/en/latest/). Relação entre arquivos de entrada e saída.

### R2

Neural Amp Modeler. [.nam file specification and change log](https://neural-amp-modeler.readthedocs.io/en/latest/model-file.html). Estrutura dos arquivos e arquiteturas; campos dependem da versão.

### R3

Neural Amp Modeler. [Training locally with the GUI](https://neural-amp-modeler.readthedocs.io/en/latest/tutorials/gui.html). Correspondência e alinhamento das gravações; não é uma instrução de captura desta entrega.

### R4

Alec Wright, Eero-Pekka Damskägg e Vesa Välimäki. [Real-Time Black-Box Modelling With Recurrent Neural Networks](https://dafx.de/paper-archive/2019/DAFx2019_paper_43.pdf). DAFx, 2019. Contexto de arquiteturas, sem atribuir ao NAM todos os resultados do estudo.
