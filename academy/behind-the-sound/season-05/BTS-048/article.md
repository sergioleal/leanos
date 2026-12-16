# O que é uma resposta ao impulso (IR)?

> Como um pequeno arquivo muda tanto o som de uma guitarra?

<!-- BTS-048; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Trocar a IR de uma caixa de guitarra pode mudar o som como se o microfone tivesse saído do centro do falante e ido para a borda. O arquivo não contém sua próxima frase de guitarra. Ele descreve uma resposta que será aplicada a qualquer frase que entrar.

A pergunta é como uma resposta pode servir para sons tão diferentes. A chave está em reconhecer uma condição: alguns sistemas respondem a um sinal maior como uma versão proporcional da resposta ao sinal menor, e combinam sinais sem criar uma interação nova entre eles.

## Um estímulo e o rastro que ele deixa

No modelo digital, um impulso unitário é uma única amostra com valor um, cercada de zeros. A saída produzida por esse estímulo é a resposta ao impulso. Ela pode ter um começo forte, pequenas oscilações e um decaimento: o sistema espalhou aquela entrada breve no tempo. [R1](#r1)

Imagine uma resposta muito simples: para cada amostra recebida, sai o mesmo valor agora e metade dele uma amostra depois. Se entra um valor 1, saem 1 e 0,5. Se entra 2, saem 2 e 1.

Agora entram 1 e 2, um logo após o outro. No primeiro instante sai 1. No segundo, a metade que ficou do primeiro valor, 0,5, encontra o 2 recém-chegado: sai 2,5. No terceiro, resta a metade do segundo valor: 1. A saída completa é 1; 2,5; 1.

Repetir esse trabalho com uma resposta maior é a ideia da convolução: cada amostra provoca sua cópia proporcional da resposta, e as contribuições se somam onde coincidem. [R1](#r1)

```mermaid
flowchart TD
    A["Entrada 1 no primeiro instante"] --> B["Resposta 1 e 0,5"]
    C["Entrada 2 no instante seguinte"] --> D["Resposta 2 e 1 deslocada"]
    B --> S["Somar onde as respostas coincidem"]
    D --> S
    S --> O["Saída 1; 2,5; 1"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Exemplo numérico inventado:** resposta de duas amostras, sem unidade física e sem representar uma caixa medida.

## O que foi capturado?

Uma IR de caixa pode representar, dentro de uma aproximação linear, o caminho que inclui falante, caixa, posição do microfone e outros elementos presentes na captura. Trocar a posição altera a resposta desse caminho. A descrição precisa informar o que entrou no arquivo; o nome “IR de caixa” não revela sozinho toda a cadeia.

Esse arquivo fixo funciona como um filtro. Se um estágio passa a distorcer de outra maneira quando você toca mais forte, uma única IR não descreve toda essa mudança. Também não reproduz automaticamente todos os ajustes de um amplificador. A condição proporcional do começo deixou de ser suficiente; a [modelagem de amplificadores](../BTS-049/article.md) trata dessa outra dificuldade.

## Para quem quer ir mais fundo

A descrição completa por uma IR depende de linearidade e invariância no tempo. Linearidade reúne a proporcionalidade e a soma usadas no exemplo. Invariância significa que adiar a entrada apenas adia a mesma resposta: o sistema não mudou de comportamento entre uma passagem e outra. [R1](#r1)

Na captura física, não é obrigatório produzir um estalo ideal. É possível usar sinais de teste mais longos, como uma varredura de frequências, e calcular a resposta a partir do que foi emitido e recebido. Métodos de varredura também permitem separar contribuições da distorção sob condições próprias. [R2](#r2)

Um arquivo longo descreve uma resposta longa; não obriga o processador a esperar esse tempo inteiro antes de emitir a primeira saída. A convolução pode ser organizada em partes para equilibrar trabalho e espera. [R3](#r3) O tamanho do rastro sonoro e o tempo para começar a responder são informações diferentes.

## Próximos conteúdos

[Anterior: reverberação](../BTS-047/article.md) · [Próximo: modelagem de amplificadores](../BTS-049/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Convolução calculada em exemplo didático; nenhuma captura ou medição executada.

### R1

Steven W. Smith. [Convolution — capítulo 6](https://www.dspguide.com/CH6.PDF). Impulso, resposta e soma de contribuições em sistemas lineares invariantes no tempo.

### R2

Angelo Farina. [Simultaneous Measurement of Impulse Response and Distortion With a Swept-Sine Technique](https://www.angelofarina.it/Public/Papers/134-AES00.PDF). Método de medição por varredura; não é um experimento executado pela Academy.

### R3

JUCE. [Convolution](https://docs.juce.com/master/classjuce_1_1dsp_1_1Convolution.html). Convolução particionada e escolhas de latência.
