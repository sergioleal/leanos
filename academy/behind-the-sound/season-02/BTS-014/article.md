# Como funciona o PCI Express?

> Como uma interface PCIe troca áudio com a memória do computador?

<!-- BTS-014; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Uma placa de áudio interna pode continuar gravando várias entradas enquanto você move janelas e edita uma pista. A CPU não precisa buscar cada amostra isoladamente na placa para que a captura avance. O dispositivo e o sistema organizam transferências para buffers de memória, que depois ficam disponíveis ao programa.

Para entender esse trabalho, precisamos sair por um momento do desenho da pista e acompanhar onde os valores são colocados. PCI Express é parte da ligação que permite à placa trocar esses dados com o computador.

## A placa participa de uma rede de ligações

**PCI Express**, ou PCIe, usa ligações seriais ponto a ponto. Serial significa que os dados são enviados em sequência no tempo. Uma ligação pode reunir uma ou mais **lanes**, vias com sinais para transmitir e receber. Os nomes x1, x4 ou x8 indicam quantas dessas vias participam da ligação, não uma contagem de canais de áudio. [R1](#r1)

A geração da tecnologia e o número de lanes influenciam a capacidade de transporte. Uma conexão x4 pode levar dados de muitas entradas e saídas: cada canal de áudio é uma sequência de amostras, e essas sequências são reunidas para atravessar a ligação. Não se reserva uma lane física para cada microfone.

O computador conecta dispositivos por uma estrutura que pode incluir controladores e switches. O caminho físico pode compartilhar recursos em outros pontos, mesmo quando a ligação imediata é ponto a ponto. Saber onde a placa foi conectada pode ser relevante para uma análise do sistema, sem permitir prever seu comportamento apenas pela posição do slot.

```mermaid
flowchart TD
    I["Captura e controlador da placa"] --> P["Transações PCIe"]
    P --> M["Buffers preparados na memória"]
    M --> A["Programa processa as amostras"]
    D["Driver e sistema"] -. "configuração e coordenação" .-> I
    I -. "notificação de progresso" .-> N["Aviso ao sistema"]
    N -. "trabalho disponível" .-> A
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** as setas contínuas acompanham a captura; as tracejadas mostram controle e notificação. O desenho abre uma passagem de trabalho e omite as repetições do fluxo. DMA, notificações e processamento precisam cooperar; não é um circuito de montagem.

## O que o DMA faz com as amostras

O driver prepara regiões de memória e descreve o trabalho ao dispositivo. Um controlador com DMA pode transferir dados para essas regiões, ou buscá-los na reprodução, sem exigir uma cópia individual de cada valor feita pela CPU. O sistema ainda precisa administrar o acesso e coordenar o uso dos buffers. [R2](#r2)

Imagine uma área preparada para receber o próximo trecho da gravação. A placa começa a preenchê-la, mas o programa precisa saber quando o material está pronto: ler no meio da entrega pode misturar dados que ainda não formam o grupo esperado. Na reprodução, o cuidado se inverte. O programa não pode substituir um trecho enquanto a saída ainda vai usá-lo. Esse acordo sobre os buffers faz parte do funcionamento do DMA.

A organização pode usar uma sequência de regiões ou um buffer circular, em que posições voltam a ser utilizadas. O tamanho e a forma de entrega influenciam o tempo disponível para o restante do trabalho. A existência de DMA não elimina essas escolhas.

## Como o sistema percebe que há trabalho pronto?

Depois de colocar dados no lugar, o dispositivo pode avisar ao sistema que há trabalho a tratar. Esse aviso é uma **interrupção**. Em PCIe, mecanismos como MSI usam uma mensagem de escrita para sinalizá-la. O aviso pode acompanhar o progresso de grupos de dados; não é preciso chamar o programa separadamente para cada amostra. A organização depende do dispositivo e do driver. [R3](#r3)

Receber o aviso de que um material chegou não é terminar o trabalho com ele. O sistema ainda precisa executar as tarefas correspondentes, o plugin precisa processar e a saída precisa ficar disponível a tempo. A transferência pode ser rápida e a espera surgir depois dela.

Essa distinção ajuda a entender por que duas placas ligadas pelo mesmo barramento podem apresentar comportamentos diferentes de latência e estabilidade. Elas podem ter controladores, buffers, drivers e mecanismos de processamento diferentes.

## Para quem quer ir mais fundo

PCIe organiza informações em pacotes e transações, incluindo solicitações de leitura e escrita. Eles têm campos de controle e custos de protocolo além dos dados úteis. A capacidade anunciada da ligação não corresponde simplesmente à quantidade de áudio que um programa consegue processar. A documentação de desempenho mostra que o resultado depende do tipo de transação e da implementação. [R4](#r4)

Esse acordo inclui onde estão os dados e quando cada participante pode confiar neles. Se o dispositivo acabou de escrever um trecho, a CPU precisa observar os valores corretos, e não uma visão desatualizada. O guia de DMA trata dessas regras de endereçamento e **coerência**, com diferentes formas de mapear a memória. É trabalho do driver e da plataforma para que o aplicativo receba o grupo certo. [R2](#r2)

O áudio ainda tem um ritmo próprio. Se 128 amostras são consumidas a 48 kHz, aquele grupo cobre cerca de 2,67 ms, independentemente de a placa usar uma ou mais lanes. A relação `N/fs` descreve a duração do áudio guardado; não mede o tempo de cada transação nem toda a ida e volta.

A placa interna também não dispensa ADC, DAC ou os estágios analógicos quando eles fazem parte do equipamento. A ligação PCIe é um trecho do [mapa da gravação](../../season-01/BTS-001/article.md#figura-1--mapa-mestre-digital), não o sistema completo de captura e escuta.

## Próximos conteúdos

[Anterior: Como funciona o Thunderbolt?](../BTS-013/article.md) · [Próximo: O que é I²S?](../BTS-015/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Intel. [PCI Express Architecture](https://www.intel.com/content/www/us/en/io/pci-express/pci-express-architecture-general.html). Interconexão serial ponto a ponto e organização em lanes. Não se transfere largura nominal para latência de áudio.

### R2

Linux Kernel. [Dynamic DMA mapping Guide](https://docs.kernel.org/core-api/dma-api-howto.html). Preparação de memória, endereçamento e coordenação entre CPU e dispositivo. Sem instruções de alteração de driver.

### R3

Linux Kernel. [MSI Driver Guide HOWTO](https://docs.kernel.org/PCI/msi-howto.html). Interrupções sinalizadas por mensagens e responsabilidades do driver.

### R4

AMD / Xilinx. [Understanding Performance of PCI Express Systems, WP350](https://docs.amd.com/api/khub/documents/4uw~7uS2eK5x7lKbNdxWlw/content). Transações, custos e condições de desempenho. Documento de engenharia usado para o mecanismo, não benchmark de interfaces atuais.
