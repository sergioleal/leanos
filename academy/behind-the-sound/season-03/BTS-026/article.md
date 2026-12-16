# Latência reportada × latência real

> O número mostrado pela DAW foi medido no seu cabo ou calculado a partir das informações do sistema?

<!-- BTS-026; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

A DAW mostra um tempo de entrada e outro de saída assim que a interface começa a funcionar. Você não conectou um cabo de teste, não enviou um sinal conhecido e não pediu uma medição. Aqueles números vieram das informações disponíveis ao programa.

É parecido com consultar o tempo de chegada num aplicativo de rotas antes de sair. A previsão usa informações disponíveis, mas não é o cronômetro de uma viagem que você acabou de fazer. Na DAW, o valor informado também pode ser bom e útil; para compará-lo com um teste, precisamos saber que caminho ele descreve.

## O sistema informa o que conhece

Uma API pode expor tempos estimados para um fluxo aberto. A documentação PaStreamInfo do PortAudio os descreve como as melhores estimativas disponíveis à implementação; os valores efetivos podem diferir dos pedidos na abertura. [R1](#r1)

O driver pode conhecer o tamanho dos grupos e outros detalhes do dispositivo. O programa pode usar essas informações para mostrar números e organizar gravação e reprodução. Isso não significa que tenha medido automaticamente o intervalo elétrico entre os conectores daquela unidade.

```mermaid
flowchart TD
    D["Driver e API informam tempos"] --> P["Valor apresentado pelo programa"]
    S["Sinal atravessa o caminho de teste"] --> M["Medição entre pontos definidos"]
    P --> C["Conferência de fronteiras e diferença"]
    M --> C
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** as duas origens de informação chegam à comparação. O desenho não supõe que a diferença pertença a um componente específico.

## Uma diferença não revela a causa inteira

Num exemplo hipotético, o programa informa 3 ms de entrada e 3,5 ms de saída para um caminho de passagem simples. Um teste entre fronteiras correspondentes encontra 8 ms de ida e volta. A diferença para a soma informada é 1,5 ms.

Essa conta não permite chamar os 1,5 ms de “custo do USB” ou “atraso do sistema operacional”. Primeiro precisamos verificar se o teste inclui as mesmas funções, se há processamento adicional, se o modo do driver é igual e se a medida foi interpretada corretamente.

Uma parte pode estar fora da informação reportada. Também pode haver erro de configuração ou deslocamento produzido pela compensação da própria DAW. Sem separar essas possibilidades, o residual ainda é uma pergunta.

## A compensação pode esconder o intervalo no desenho da sessão

Ao gravar o retorno de uma saída, a DAW pode posicionar o arquivo usando os tempos conhecidos de entrada e saída. A distância visual entre os eventos deixa de mostrar necessariamente toda a viagem. O manual do Ardour explica como as informações de latência participam do alinhamento. [R2](#r2)

Esse alinhamento é desejável na gravação de uma execução. Num teste, porém, precisa ser conhecido. Você pode usar uma ferramenta feita para medir o percurso ou registrar como o programa compensa e como essa compensação foi tratada. “Os dois ataques estão alinhados na tela” não demonstra, por si só, tempo de viagem zero.

Da mesma forma, corrigir a posição do arquivo não reduz a espera que o músico ouviu durante a gravação. O posicionamento é uma operação sobre o material disponível; a nota ao vivo teve de atravessar o caminho.

## Para quem quer ir mais fundo

A latência reportada pode fazer parte de uma cadeia de informações. Um plugin declara seu atraso adicional; o host calcula relações entre rotas; o sistema apresenta o caminho conforme sua API. JUCE documenta a declaração do atraso do processador, e JACK mantém informações de latência por sentido e conexão. [R3](#r3) [R4](#r4)

Por isso, anote se o número veio do painel do fabricante, de uma API, da soma mostrada na DAW ou de uma ferramenta física. “Reportada” não significa necessariamente incorreta, e “medida” não significa automaticamente bem medida.

Se a gravação voltou deslocada, esses dados ajudam a decidir como corrigir a compensação. Para explicar a causa do deslocamento, porém, ainda pode ser preciso outro teste. A correção prática e a explicação de engenharia podem avançar em momentos diferentes; uma diferença sem causa isolada continua sendo uma pergunta em aberto.

## Próximos conteúdos

[Anterior: frequências maiores reduzem a latência?](../BTS-025/article.md) · [Próximo: como medir latência corretamente?](../BTS-027/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Valores de 3, 3,5 e 8 ms construídos para explicar a comparação, sem medição própria.

### R1

PortAudio. [PaStreamInfo](https://files.portaudio.com/docs/v19-doxydocs/structPaStreamInfo.html). Estimativas de latência para um fluxo aberto e distinção do valor solicitado.

### R2

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Compensação e alinhamento, com arquitetura específica do manual.

### R3

JUCE. [AudioProcessor](https://docs.juce.com/master/classjuce_1_1AudioProcessor.html). getLatencySamples e setLatencySamples: atraso declarado pelo processador.

### R4

JACK. [Managing and determining latency](https://jackaudio.org/api/group__LatencyFunctions.html). Informações de captura e reprodução no grafo de conexões.
