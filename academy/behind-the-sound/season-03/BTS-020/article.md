# O que realmente é latência?

> Quando você toca e o som demora a responder, onde começa e onde termina essa espera?

<!-- BTS-020; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você toca uma nota com um amplificador virtual e sente o som um pouco atrás da mão. Depois grava a mesma frase e encontra a região de áudio bem alinhada à base. As duas observações podem estar corretas: a posição de uma gravação na sessão e a resposta que chegou aos fones durante a execução são coisas diferentes.

Chamamos de **latência** o tempo entre dois pontos escolhidos de um percurso. Para entender um valor, precisamos saber quais são esses pontos. “Esta interface tem 3 ms” deixa uma parte essencial da informação de fora.

## A nota atravessa mais de um trecho

Na monitoração pelo computador, o sinal entra na interface, vira amostras, chega ao programa, passa pelo efeito e volta à saída. A latência de entrada acompanha a passagem até o ponto de entrega ao software. A de saída acompanha a passagem do software até a saída correspondente. As fronteiras exatas dependem do sistema que informa esses valores; a documentação de áudio do Windows, por exemplo, distingue captura e reprodução. [R1](#r1)

O músico tocando através desse caminho sente a combinação dos trechos de entrada, processamento e saída. Costuma-se falar em **ida e volta**, ou *round-trip*, mas ainda precisamos dizer de onde até onde. Uma medição elétrica entre conectores não inclui automaticamente o trajeto do alto-falante até o ouvido.

```mermaid
flowchart TD
    I["Entrada do sinal"] --> C["Captura e entrega ao programa"]
    C --> P["Processamento ao vivo"]
    P --> S["Entrega e reprodução na saída"]
    S --> A["Propagação até o ouvido"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** cada medição escolhe suas fronteiras neste caminho. A etapa acústica só entra quando o destino está depois dela. O [mapa da gravação](../../season-01/BTS-001/article.md#figura-1--mapa-mestre-digital) separa o ramo gravado do que você escuta.

Um teclado controlador muda o começo da história. A tecla produz um evento de controle, e o instrumento virtual gera áudio no computador. Não há necessariamente uma captura por ADC antes desse som. Usar a latência de ida e volta de uma entrada analógica para descrever esse caso acrescentaria um trecho que a nota não percorreu.

## A gravação pode voltar de lugar; a escuta já aconteceu

O programa pode usar informações de latência para posicionar o material gravado e manter pistas alinhadas. Também pode antecipar a leitura de um arquivo já existente. A documentação do Ardour explica essa compensação no contexto de sua arquitetura. [R2](#r2)

Isso ajuda a explicar a frase gravada na posição esperada. Não faz o efeito chegar antes aos fones durante a execução: a próxima nota ainda não existia para ser lida antecipadamente. Para ouvir uma entrada com menos espera, é preciso mudar o caminho ou suas condições reais.

A monitoração direta da interface oferece outro percurso, que pode evitar a passagem pelo programa. Nesse caso, você pode escutar a entrada com rapidez, mas deixar de ouvir o amplificador virtual que está na DAW. Ouvir a entrada direta e a processada juntas também pode alterar o timbre e tornar a comparação confusa.

## O número precisa acompanhar o percurso

Imagine uma medida começando na saída elétrica e terminando numa entrada ligada a ela por cabo. Esse teste inclui reprodução e captura, mas não o ato de tocar uma guitarra nem a acústica do palco. Uma ferramenta de loopback mede esse caminho definido, como documentado para jack_iodelay. [R3](#r3)

Já o tempo nominal de 128 amostras diz quanto áudio cabe naquele grupo, numa determinada taxa. Não informa sozinho quantos grupos, filtros e outras etapas participam da resposta. Essa diferença será desenvolvida no [artigo sobre buffers](../BTS-021/article.md).

## Para quem quer ir mais fundo

Pense em marcar o tempo de uma viagem inteira e depois somar de novo um trecho que já estava dentro dela. A conta cresce, mas o caminho não. Em áudio, acontece o mesmo se a latência informada de saída já inclui um buffer e você o acrescenta outra vez. O tempo de uma tarefa que cabe dentro de um ciclo já contado também não deve ser somado automaticamente como uma espera extra.

A API de latência do JACK mantém informações separadas para captura e reprodução e considera os caminhos conectados. [R4](#r4) Um número só tem utilidade junto da definição que o produziu. Ao comparar duas configurações, preserve o começo, o fim e o roteamento; então a diferença poderá ser investigada no mesmo caminho.

## Próximos conteúdos

[Anterior: largura de banda não é latência](../../season-02/BTS-019/article.md) · [Próximo: como funciona um buffer de áudio?](../BTS-021/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Percursos conceituais; sem medições próprias.

### R1

Microsoft. [Low Latency Audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio). Definições de captura e reprodução no contexto do sistema; não representam uma fronteira universal para toda API.

### R2

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Alinhamento e leitura antecipada; os detalhes do manual assumem seu backend indicado.

### R3

JACK. [jack_iodelay — manual distribuído pelo Arch Linux](https://man.archlinux.org/man/jack_iodelay.1.en). Percurso de loopback e participação dos conversores presentes.

### R4

JACK. [Managing and determining latency](https://jackaudio.org/api/group__LatencyFunctions.html). Fronteiras de captura, reprodução e caminhos no grafo.
