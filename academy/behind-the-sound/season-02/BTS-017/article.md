# Áudio sobre Ethernet

> Como vários canais podem atravessar uma rede e continuar chegando a tempo de tocar?

<!-- BTS-017; Behind the Sound; Temporada 2; versão 0.1; 2026-12-08;
estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha e histórico em publication.md. -->

No palco, os microfones entram numa unidade próxima dos músicos. A mesa fica longe, mas recebe os canais por uma conexão de rede. A redução de cabos analógicos não elimina o trabalho de organizar cada sinal: o áudio precisa ser convertido, identificado, transportado e reproduzido no tempo certo.

Uma rede pode levar muitos fluxos ao mesmo tempo. Para áudio, importa tanto a capacidade quanto a coordenação entre origem e destino.

## Amostras que precisam encontrar seu destino

Um transmissor reúne amostras em pacotes com informações que ajudam o receptor a reconhecer o fluxo e organizar os dados. Os equipamentos da rede encaminham essas unidades por ligações compartilhadas. O caminho pode incluir switches, que recebem tráfego e o enviam às saídas apropriadas.

Quando vários fluxos querem a mesma saída, pode haver espera. Por isso, o instante de chegada de cada pacote não é necessariamente espaçado com a mesma regularidade das amostras de áudio. O receptor precisa armazenar dados e preparar sua reprodução; não deve usar cada chegada de pacote como se ela fosse diretamente o relógio do DAC.

```mermaid
flowchart TD
    A["Captura e transmissão"] --> P["Pacotes do fluxo de áudio"]
    P --> S["Rede e encaminhamento"]
    S --> B["Recepção e buffer"]
    B --> R["Reprodução no tempo previsto"]
    K["Referência temporal compatível"] -. "sincronização" .-> A
    K -. "sincronização" .-> R
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o bloco de referência representa o serviço de tempo do sistema, não um aparelho ou cabo extra obrigatório. O percurso concreto depende da tecnologia de rede, dos formatos e da configuração. O buffer não cria dados que deixaram de chegar a tempo.

Em sistemas sincronizados, origem e destino usam uma referência temporal compatível e uma condição de reprodução prevista. O buffer de recepção permite esperar pelos pacotes que demoram mais, até um limite definido. Se a margem for pequena demais para o caminho, dados atrasados podem não servir mais ao instante de reprodução. Se for maior, cresce a espera admitida antes da escuta. Os sistemas de áudio em rede tratam justamente essa relação entre tempo e entrega. [R1](#r1)

## Dante organiza uma solução de áudio em rede

**Dante** é uma tecnologia da Audinate com transporte e recursos de configuração para fluxos de áudio. Você pode selecionar quais canais de um transmissor chegarão a um receptor, em vez de determinar cada conexão apenas mudando cabos físicos.

Alguns dispositivos Dante também oferecem modos de interoperabilidade com AES67. Isso exige suporte dos equipamentos e uma configuração compatível; não significa que todo Dante seja automaticamente qualquer outro sistema de áudio em rede. A documentação do controlador distingue fluxos nativos Dante e fluxos RTP usados na interoperabilidade, com ajustes próprios de formato e recepção. [R2](#r2)

O relógio também precisa ser tratado no domínio correto. PTP é um protocolo de sincronização de tempo usado em sistemas desse tipo. Versão, parâmetros e compatibilidade dos participantes importam; ter “PTP” em duas fichas não prova que os aparelhos estejam sincronizados na mesma condição. A documentação de integração da Audinate explicita diferenças desse tipo. [R3](#r3)

## AES67 e AVB têm papéis diferentes

**AES67** é um padrão de interoperabilidade de áudio sobre IP. Ele estabelece condições comuns para que implementações compatíveis consigam trocar fluxos. Isso não transforma todas as ferramentas de descoberta, configuração e controle de um sistema em funções idênticas às de outro. A apresentação da AES situa esse objetivo de interoperabilidade, e os modos de recepção precisam ser conferidos no equipamento. [R4](#r4)

**AVB**, Audio Video Bridging, reúne padrões que acrescentam recursos de tempo e tráfego à rede, como sincronização, reserva de recursos e regras de encaminhamento. Para aproveitar essas condições ao longo do percurso, os participantes e os elementos da rede precisam ter o suporte necessário. Não basta trocar a mesa e conservar qualquer switch supondo que o caminho inteiro ganhou essas funções. [R1](#r1)

Perfis de aplicação e certificação, como os de Milan-AVB, procuram definir combinações interoperáveis desses recursos. A documentação da Avnu mostra que a capacidade dos equipamentos de rede faz parte dessa verificação. Os nomes Dante, AES67 e AVB não descrevem simplesmente três modelos equivalentes de cabo ou de placa de som. [R5](#r5)

## Para quem quer ir mais fundo

Num exemplo sem compressão, 64 canais a 48 kHz com 24 bits por amostra representam `64 × 48000 × 24 = 73.728.000 bit/s`, ou 73,728 Mbit/s, numa direção. Se cada valor ocupar 32 bits no transporte, a parcela passa a 98,304 Mbit/s. Cabeçalhos, organização dos pacotes e outros custos ainda precisam ser considerados.

Essa conta não garante o funcionamento de um sistema numa rede com determinado número impresso na porta. Também importam o tráfego compartilhado, a topologia, a configuração, os recursos dos equipamentos e o orçamento de recepção. Não se publica aqui uma medição ou uma configuração universal para uma rede real.

O tempo configurado no receptor é uma parcela do percurso. Antes dele existem captura e preparação dos pacotes; depois podem existir processamento e conversão de saída. A opção de latência RTP documentada em um dispositivo não substitui uma medição completa entre entrada e escuta. [R2](#r2)

Se o sistema também envolve um computador, seu acesso aos canais pode passar por hardware e drivers específicos ou por software de áudio em rede. Esses caminhos têm exigências próprias. A rede levou as amostras entre pontos; a arquitetura que as entrega à DAW continua precisando ser identificada.

## Próximos conteúdos

[Anterior: ADAT, S/PDIF, AES3 e MADI](../BTS-016/article.md) · [Próximo: USB × Thunderbolt × PCIe × I²S](../BTS-018/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Esquemas conceituais e contas ilustrativas; sem medições próprias ou ranking de produtos.

### R1

Avnu Alliance. [FAQs — AVB, TSN e deterministic networking](https://avnu.org/faqs/). Sincronização, reserva de recursos, encaminhamento e cumprimento de tempos de apresentação. Não adotadas promessas comerciais de interoperabilidade universal.

### R2

Audinate. [Dante Controller User Guide — RTP Config Tab](https://dev.audinate.com/GA/dante-controller/userguide/webhelp/content/rtp_config_tab.htm). Distinção entre fluxos nativos e interoperabilidade, formatos e latência de recepção. Recursos dependem do dispositivo.

### R3

Audinate. [PTPv2 clocking options for AES67 / SMPTE Interoperability with Dante](https://support.getdante.com/hc/en-gb/articles/5508285410847-PTPv2-clocking-options-for-AES67-SMPTE-Interoperability-with-Dante). Compatibilidade e parâmetros de sincronização. Não se presume suporte igual em todos os produtos Dante.

### R4

Audio Engineering Society. [Network Audio Systems](https://aes.org/aes-network-audio-systems/). Apresentação pública e referências ao objetivo de interoperabilidade de AES67. Não foi alegada consulta integral da norma, cuja prévia não ficou acessível.

### R5

Avnu Alliance. [Network Product Certification Program](https://avnu.org/network-product-certification-program/). Perfis e certificação de equipamentos de rede, incluindo Milan-AVB. Sem guia de compra ou garantia para uma rede não verificada.
