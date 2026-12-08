# O que é um driver de áudio?

> Por que a interface aparece no computador, mas nem sempre funciona do mesmo jeito em cada programa?

<!-- BTS-002; Behind the Sound; Temporada 1; versão 0.1; 2026-12-08;
estado Revisão editorial e técnica concluída; publicação direta autorizada. Ficha e histórico em publication.md. -->

Você conecta a interface, o computador reconhece seu nome e um vídeo toca normalmente. Abre a DAW, porém, e a entrada da guitarra não aparece. Ou aparece, mas a resposta ao tocar fica muito diferente. O cabo USB não mudou. O programa pode estar usando outro caminho de áudio.

Reconhecer um dispositivo e disponibilizar suas entradas a um programa são etapas relacionadas, mas não equivalentes. Entre a DAW e a interface existe software que organiza essa comunicação.

## O programa precisa pedir áudio de um jeito conhecido

A interface entrega e recebe dados, mas cada programa não pode adivinhar sozinho como controlar todo equipamento existente. O sistema oferece maneiras de consultar dispositivos, abrir canais, escolher formatos e trocar amostras. Uma dessas maneiras é uma **API**, uma interface de programação: o conjunto de operações que o programa pode solicitar.

O **driver** é o software que participa do controle e da transferência de dados do dispositivo para o sistema. Ele precisa lidar com os recursos que a interface oferece. A API dá ao programa uma forma de pedir; o driver e as demais camadas realizam a ligação com o equipamento. Os nomes das camadas variam entre sistemas, por isso chamar tudo de “o driver” pode esconder diferenças importantes. [R1](#r1) [R2](#r2)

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

Em muitos programas de áudio no Windows, você encontra **ASIO**, um padrão de comunicação desenvolvido pela Steinberg. O programa usa essa interface de software para trocar áudio com uma implementação compatível. Pode haver um driver do fabricante ou uma solução que se apoia em outras camadas do sistema. Ter ASIO no nome não informa sozinho quais caminhos foram eliminados nem qual latência será obtida. [R3](#r3)

O Windows também oferece APIs como **WASAPI**. Conforme o modo e a implementação, o áudio pode passar por serviços compartilhados com outros programas ou usar um acesso exclusivo. Esses caminhos têm condições próprias de formato e processamento; nenhum nome garante sozinho o resultado de uma sessão. [R5](#r5)

No macOS, **Core Audio** é um conjunto de serviços de áudio, com APIs e uma camada que apresenta os dispositivos aos programas. Não é o nome de um único driver universal que torna todos os equipamentos iguais. A documentação da Apple separa o acesso ao hardware das funções oferecidas aos aplicativos. [R1](#r1)

No Linux, **ALSA** reúne infraestrutura de áudio, incluindo drivers no núcleo e interfaces usadas pelos programas. Pode haver outros serviços entre a aplicação e essa base. Isso não transforma cada nome encontrado nas configurações numa peça de hardware diferente. A documentação do kernel mostra como os serviços que trocam amostras de áudio dependem das funções implementadas pelo driver. [R2](#r2)

Esses nomes pertencem a arquiteturas distintas. Comparar apenas as siglas não permite concluir qual terá melhor som ou menor atraso em qualquer computador.

## “Funciona sem instalar driver” ainda usa um driver

Um dispositivo compatível com uma classe padronizada pode usar um driver que já acompanha o sistema. No Windows, por exemplo, existe suporte de sistema para dispositivos USB Audio 2.0 compatíveis. Isso dispensa uma instalação separada em certas condições; não elimina a função do driver. [R4](#r4)

O fabricante ainda pode oferecer recursos, controles ou caminhos específicos. Compatibilidade básica, acesso a todos os canais e disponibilidade de um modo de baixa latência são perguntas diferentes. A resposta depende do dispositivo, do sistema e do programa.

Se uma interface funciona num aplicativo e não em outro, confira o dispositivo selecionado, a API utilizada, os canais habilitados e o formato aceito. Não conclua imediatamente que a interface mudou de qualidade ou que o conector está com defeito.

## O buffer não é um botão de qualidade sonora

O áudio precisa chegar continuamente, mas o computador costuma trabalhar com grupos de amostras. Esses grupos ficam em buffers enquanto as etapas fazem seu trabalho. Grupos menores podem reduzir certas esperas e, ao mesmo tempo, exigir que o sistema responda com mais frequência.

Se ele perde um prazo, podem aparecer interrupções ou estalos. Se você aumenta um buffer e o problema some, isso indica uma relação com o funcionamento temporal; não identifica sozinho qual tarefa, driver ou processamento causou a falha. Os serviços do Windows, por exemplo, documentam a participação de APIs, buffers e drivers nesse percurso. [R5](#r5)

A regulagem procura uma condição em que o conjunto consiga trabalhar. O menor número disponível não garante uma sessão estável, assim como um número maior não significa que as amostras tenham menos detalhe.

## Para quem quer ir mais fundo

O tempo nominal de um grupo de N amostras a uma taxa fs é `N/fs`. Para 128 amostras a 48.000 por segundo, são aproximadamente 2,67 ms. Essa conta informa quanto áudio cabe naquele grupo. Não mede, por si só, o tempo de entrada, processamento e saída do sistema inteiro.

Além desse grupo, podem existir outras filas, conversores, processamento do dispositivo e atrasos dos efeitos. A DAW pode exibir uma estimativa baseada nas informações que recebe. Uma medição de ida e volta usa pontos físicos definidos e responde a outra pergunta. Escolher uma API ou trocar um driver pode mudar partes desse caminho, sem permitir atribuir todo o resultado a uma única sigla.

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
