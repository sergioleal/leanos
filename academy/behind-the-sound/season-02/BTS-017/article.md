# Áudio sobre Ethernet

> Como vários canais podem atravessar uma rede e continuar chegando a tempo de tocar?

<!-- BTS-017; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

No palco, os microfones entram numa unidade próxima dos músicos. A mesa fica longe, mas recebe os canais por uma conexão de rede. A redução de cabos analógicos não elimina o trabalho de organizar cada sinal: o áudio precisa ser convertido, identificado, transportado e reproduzido no tempo certo.

Levar os dados até a outra ponta é parte do trabalho. É como entregar as partes de uma música aos músicos: o material precisa chegar, mas isso ainda não combina quando cada um vai começar. No áudio em rede, as amostras dizem o que reproduzir; a organização temporal ajuda a determinar quando.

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

Com **Dante**, tecnologia da Audinate, parte da passagem de som muda da troca de cabos para a escolha de rotas. Você seleciona quais canais de um transmissor devem chegar a um receptor: a voz pode seguir para a mesa e para outro destino compatível sem que cada rota exija um cabo analógico separado. O sistema reúne transporte e recursos para configurar esses fluxos.

Alguns equipamentos Dante também permitem trocar áudio com implementações de outros sistemas por um modo compatível com AES67. Para esse encontro, ambas as pontas precisam oferecer as funções e os ajustes necessários. A documentação do controlador separa esses fluxos de interoperabilidade dos fluxos nativos Dante; o nome no painel não faz toda a configuração por você. [R2](#r2)

Os participantes também precisam combinar suas referências de tempo. **PTP** é um protocolo usado para distribuir informações de sincronização e ajudar nesse ajuste. Para se entenderem, os aparelhos precisam de versões e parâmetros compatíveis; o nome sozinho ainda não diz qual referência estão seguindo. A documentação da Audinate explica essas escolhas no encontro com outros sistemas. [R3](#r3)

## AES67 e AVB têm papéis diferentes

**AES67** define condições comuns para trocar áudio sobre IP entre implementações compatíveis. É um acordo sobre esse intercâmbio, não a promessa de que todos os programas de controle virarão o mesmo programa. Dois sistemas podem conseguir trocar um fluxo e continuar diferentes na descoberta de dispositivos e no modo de escolher canais. Esse é o objetivo de interoperabilidade apresentado pela AES. [R4](#r4)

**AVB**, Audio Video Bridging, procura organizar também as condições da viagem: sincronização, reserva de recursos e regras para encaminhar o tráfego. A intenção é que fluxos com exigência temporal encontrem recursos previstos para atendê-los. Como os dados atravessam equipamentos intermediários, esses participantes também precisam oferecer as funções necessárias; uma mesa compatível não acrescenta esse trabalho a um switch que não o suporta. [R1](#r1)

Perfis de aplicação e certificação, como os de Milan-AVB, procuram definir combinações interoperáveis desses recursos. A documentação da Avnu mostra que a capacidade dos equipamentos de rede faz parte dessa verificação. Os nomes Dante, AES67 e AVB não descrevem simplesmente três modelos equivalentes de cabo ou de placa de som. [R5](#r5)

## Para quem quer ir mais fundo

Num exemplo sem compressão, 64 canais a 48 kHz com 24 bits por amostra representam `64 × 48000 × 24 = 73.728.000 bit/s`, ou 73,728 Mbit/s, numa direção. Se cada valor ocupar 32 bits no transporte, a parcela passa a 98,304 Mbit/s. Cabeçalhos, organização dos pacotes e outros custos ainda precisam ser considerados.

A conta responde quanto ocupam as amostras nesse modelo. Para saber se a rede sustenta a apresentação, ainda precisamos incluir os pacotes, o tráfego que divide as saídas e as esperas do caminho. Uma porta com capacidade nominal suficiente não garante, sozinha, que todo pacote útil chegue antes de tocar. Estes números são cálculos, sem medição de uma rede real.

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
