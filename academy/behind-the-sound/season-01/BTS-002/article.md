# O que é um driver de áudio?

> Por que a interface aparece no computador, mas nem sempre funciona do mesmo jeito em cada programa?

<!-- BTS-002; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você conecta a interface, o computador reconhece seu nome e um vídeo toca normalmente. Abre a DAW, porém, e a entrada da guitarra não aparece. Ou aparece, mas a resposta ao tocar fica muito diferente. O cabo USB não mudou. O programa pode estar usando outro caminho de áudio.

É parecido com chegar à passagem de som: o técnico reconhecer seu equipamento ainda não significa que sua voz já foi enviada ao fone certo. Há pedidos e conexões a organizar. No computador, esse trabalho é feito por software entre o programa e o dispositivo.

## O programa precisa pedir áudio de um jeito conhecido

Na passagem de som, “mais voz no meu fone” é um pedido que o técnico sabe interpretar. A DAW também precisa fazer pedidos conhecidos: quais entradas existem? Posso abrir estes canais? Como entrego o próximo grupo de áudio? O conjunto de operações oferecido ao programa é uma **API**, uma interface de programação.

O **driver** participa do lado que faz esses pedidos encontrarem o equipamento: controla funções e ajuda a organizar a transferência dos dados. Ele precisa conhecer os recursos oferecidos pelo dispositivo. Na comparação, a API é o modo conhecido de pedir; executar o trabalho exige o driver e outros serviços do sistema. Essas funções podem ser agrupadas de maneiras diferentes em cada plataforma. [R1](#r1) [R2](#r2)

```mermaid
flowchart TD
    P["DAW ou aplicativo"] --> A["API e serviços de áudio"]
    A --> D["Driver do dispositivo"]
    D --> T["Transporte e controladores"]
    T --> I["Interface de áudio"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** as setas mostram relações entre camadas. Entrada e saída trafegam nos dois sentidos, embora o desenho siga a leitura do programa ao dispositivo. Algumas arquiteturas agrupam ou acrescentam serviços; não é uma pilha idêntica para todos os sistemas.

## Os nomes que aparecem nas configurações

No Windows, você pode encontrar **ASIO** nas opções da DAW. Esse padrão, desenvolvido pela Steinberg, dá ao programa uma forma de trocar áudio com uma implementação compatível. Ela pode ser fornecida pelo fabricante ou trabalhar sobre outros serviços do sistema. [R3](#r3)

Outra opção do Windows é **WASAPI**. Aqui, faz diferença como o acesso foi aberto: em um modo, o caminho pode ser compartilhado com outros programas; em outro, o aplicativo pode pedir acesso exclusivo. O vídeo tocar normalmente e a DAW não encontrar a entrada pode envolver justamente escolhas diferentes de dispositivo e acesso. [R5](#r5)

No macOS, o nome **Core Audio** reúne serviços que ajudam os programas a acessar áudio e dispositivos. No Linux, **ALSA** inclui a base de drivers e interfaces, e pode haver outros serviços entre essa base e o aplicativo. [R1](#r1) [R2](#r2)

As siglas ajudam você a localizar qual caminho está selecionado. Não são um pódio de qualidade: para entender o resultado, ainda precisamos saber quais funções foram abertas e que trabalho o conjunto consegue cumprir.

## “Funciona sem instalar driver” ainda usa um driver

Um dispositivo compatível com uma classe padronizada pode usar um driver que já acompanha o sistema. No Windows, por exemplo, existe suporte de sistema para dispositivos USB Audio 2.0 compatíveis. Isso dispensa uma instalação separada em certas condições; não elimina a função do driver. [R4](#r4)

O fabricante ainda pode oferecer recursos, controles ou caminhos específicos. Compatibilidade básica, acesso a todos os canais e disponibilidade de um modo de baixa latência são perguntas diferentes. A resposta depende do dispositivo, do sistema e do programa.

Se uma interface funciona num aplicativo e não em outro, confira o dispositivo selecionado, a API utilizada, os canais habilitados e o formato aceito. Não conclua imediatamente que a interface mudou de qualidade ou que o conector está com defeito.

## O buffer não é um botão de qualidade sonora

O áudio precisa chegar continuamente, mas o computador costuma trabalhar com grupos de amostras. Esses grupos ficam em buffers enquanto as etapas fazem seu trabalho. Grupos menores podem reduzir certas esperas e, ao mesmo tempo, exigir que o sistema responda com mais frequência.

Se ele perde um prazo, podem aparecer interrupções ou estalos. Se você aumenta um buffer e o problema some, isso indica uma relação com o funcionamento temporal; não identifica sozinho qual tarefa, driver ou processamento causou a falha. Os serviços do Windows, por exemplo, documentam a participação de APIs, buffers e drivers nesse percurso. [R5](#r5)

Você está ajustando margem para o trabalho chegar a tempo, não escolhendo a resolução da guitarra. Um número maior pode responder mais devagar e parar de estalar, sem retirar detalhe das amostras. O menor valor que aparece na lista só é útil se o conjunto consegue sustentá-lo durante a execução.

## Para quem quer ir mais fundo

O tempo nominal de um grupo de N amostras a uma taxa fs é `N/fs`. Para 128 amostras a 48.000 por segundo, são aproximadamente 2,67 ms. Essa conta informa quanto áudio cabe naquele grupo. Não mede, por si só, o tempo de entrada, processamento e saída do sistema inteiro.

Depois dessa conta, ainda precisamos seguir a nota: ela pode passar por outras filas, conversores e efeitos antes de chegar aos fones. O número exibido pela DAW pode ser uma estimativa das partes que o sistema conhece. Para observar uma viagem física, uma ferramenta de medição precisa marcar começo e fim. Trocar API ou driver pode mudar a viagem; o nome da opção sozinho não conta quanto ela vai durar.

## Próximos conteúdos

[Anterior: o fluxo completo de uma gravação](../BTS-001/article.md) · [Próximo: como funciona uma interface de áudio?](../BTS-003/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e cálculos identificados; sem medições próprias.

### R1

Apple. [Core Audio Essentials](https://developer.apple.com/library/archive/documentation/MusicAudio/Conceptual/CoreAudioOverview/CoreAudioEssentials/CoreAudioEssentials.html). Seção API Architectural Layers. Documento de arquitetura do acervo; não utilizado como guia de compatibilidade de versões atuais.

### R2

Takashi Iwai / Linux Kernel. [Writing an ALSA Driver](https://cdn.kernel.org/doc/html/latest/sound/kernel-api/writing-an-alsa-driver.html). Infraestrutura do núcleo e camada PCM. O documento não descreve toda configuração possível de áudio no Linux.

### R3

Steinberg. [About the Steinberg built-in ASIO Driver](https://helpcenter.steinberg.de/hc/en-us/articles/17863730844946-About-the-Steinberg-built-in-ASIO-Driver). Padrão ASIO e exemplo de implementação sobre serviços do sistema. Não são recomendados instaladores ou produtos.

### R4

Microsoft. [USB Audio 2.0 drivers](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/usb-2-0-audio-drivers). Driver de classe incluído no sistema e relação com implementações de fabricantes. Compatibilidade depende das condições documentadas.

### R5

Microsoft. [Low Latency Audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio). APIs, buffers, drivers e definição dos percursos de latência. O exemplo N/fs é calculado, não medido.
