# Como funciona uma reverberação?

> Como uma voz gravada de perto passa a sugerir uma sala?

<!-- BTS-047; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Uma palma num quarto com cortinas e a mesma palma num salão vazio deixam rastros diferentes. O som chega pelo caminho direto e depois por caminhos que envolveram paredes, piso e teto. Esses percursos têm comprimentos e perdas diferentes.

Na gravação de uma voz bem próxima do microfone, podemos ter pouco desse ambiente. Um reverb acrescenta uma resposta que sugere espaço, mesmo quando a voz original foi registrada em outro lugar.

## De reflexos reconhecíveis a uma cauda

As primeiras reflexões podem chegar suficientemente separadas para revelar algo sobre as distâncias do espaço. Depois, tantas trajetórias se sobrepõem que fica difícil acompanhar cada uma: ouvimos uma cauda mais densa. A absorção dos materiais e do ar também muda o equilíbrio dessa cauda enquanto ela decai.

Um reverb digital pode construir essa sensação com atrasos, misturas e filtros. Para prolongar o som sem guardar cada trajeto possível de uma sala, projetos algorítmicos reaproveitam sinal em redes de atrasos. As conexões e perdas determinam como a energia se espalha e desaparece. [R1](#r1)

```mermaid
flowchart TD
    I["Voz de entrada"] --> D["Caminho direto"]
    I --> E["Primeiras reflexões"]
    I --> T["Cauda densa e filtrada"]
    D --> S["Mistura de saída"]
    E --> S
    T --> S
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Organização conceitual:** o desenho separa funções audíveis, sem especificar a arquitetura interna de um plugin. Redes reais podem compartilhar etapas.

## A sala sugerida pelos controles

Predelay costuma introduzir um intervalo antes do início do caminho reverberado. Ele pode permitir ouvir o começo de uma palavra com mais separação da resposta do ambiente. Isso não obriga a atrasar a voz direta nem informa, sozinho, o tamanho de uma sala real.

Decay ou tempo de reverberação trata da duração do decaimento, conforme a definição adotada pelo efeito. Damping muda como regiões do som perdem energia; uma cauda que perde agudos mais depressa fica progressivamente mais escura. Diffusion está ligada ao espalhamento e à densidade das reflexões na implementação. O mesmo nome de controle não promete a mesma curva em todos os algoritmos.

É possível ouvir uma cauda longa que deixa as palavras reconhecíveis e outra que as encobre. A diferença pode estar no começo da resposta, na distribuição das reflexões e no equilíbrio entre direto e reverberado, além da duração total. “Mais reverb” não é uma única mudança.

## Outra maneira de trazer um espaço

Em vez de construir a resposta com uma rede ajustável, um plugin pode usar uma resposta ao impulso, a IR: um registro de como determinado caminho espalha um estímulo breve pelo tempo. A convolução aplica essa resposta ao novo áudio. [R2](#r2)

Isso permite reproduzir características de uma configuração capturada, como posições específicas de fonte e microfone numa sala. Mover o microfone real muda os caminhos; uma IR fixa não acompanha essa mudança por conta própria. Um reverb algorítmico, por sua vez, pode oferecer controles que reorganizam sua rede ou introduzem pequenas variações. Há ainda projetos que combinam abordagens.

## Para quem quer ir mais fundo

RT60 é o tempo associado a uma queda de 60 dB no decaimento. Não significa que o som desaparece exatamente ali. Salas e algoritmos podem decair de formas diferentes conforme a frequência; um único valor não descreve todo o comportamento. [R1](#r1)

A duração da resposta também não determina, sozinha, quanto o plugin demora para começar a entregar áudio. Há implementações de convolução particionada que oferecem opções distintas de latência para a mesma ideia de processamento. [R2](#r2) Uma cauda de segundos pode começar rapidamente. É a organização do algoritmo, junto do caminho de áudio, que esclarece essa espera.

## Próximos conteúdos

[Anterior: delay digital](../BTS-046/article.md) · [Próximo: resposta ao impulso](../BTS-048/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Exemplos acústicos conceituais, sem captura de sala ou teste perceptivo.

### R1

Julius O. Smith III. [Artificial Reverberation](https://www.dsprelated.com/freebooks/pasp/Artificial_Reverberation.html). Reflexões, redes de atrasos, perdas e tempo de reverberação.

### R2

JUCE. [Convolution](https://docs.juce.com/master/classjuce_1_1dsp_1_1Convolution.html). Processamento por IR e opções de particionamento e latência.
