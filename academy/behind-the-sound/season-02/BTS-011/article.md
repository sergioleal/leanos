# Como funciona o áudio USB?

> Como uma interface entrega áudio contínuo por uma conexão que troca dados em pacotes?

<!-- BTS-011; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você toca uma nota e o som precisa continuar nos fones enquanto o computador recebe a guitarra, processa os efeitos e devolve o resultado. No trecho USB, essa continuidade não exige que cada amostra faça uma viagem separada. A interface e o computador trocam grupos de dados e mantêm amostras disponíveis para a reprodução.

O trabalho é coordenar a chegada desses grupos com o ritmo do áudio. Ter capacidade para transportar os dados é necessário, mas eles também precisam estar disponíveis quando serão usados.

## Quem organiza a conversa?

Para gravar a guitarra e devolver o efeito aos fones, o computador precisa coordenar trocas nos dois sentidos. Nessa ligação, ele é o **host**: seu controlador USB organiza quando os dados são enviados e recebidos. A interface atende como dispositivo, oferecendo os caminhos de captura e reprodução. [R1](#r1)

Dentro dessa conversa, a captura e a reprodução têm destinos lógicos próprios, chamados **endpoints**. Um deles pode fornecer o áudio que está sendo gravado; outro, receber o que vai tocar. São caminhos da comunicação, diferentes dos conectores de microfone e fones. As siglas ajudam a seguir o sentido a partir do computador: **IN** entra nele; **OUT** sai dele. [R2](#r2)

```mermaid
flowchart TD
    C["Captura na interface"] --> I["Endpoint IN"]
    I --> H["Controlador USB do computador"]
    H --> M["Amostras para o programa"]
    P["Reprodução do programa"] --> H2["Controlador USB do computador"]
    H2 --> O["Endpoint OUT"]
    O --> R["Reprodução na interface"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** os dois desenhos separam os sentidos da comunicação, não dois computadores ou dois cabos obrigatórios. Conversores e circuitos analógicos foram omitidos. O [mapa da gravação](../../season-01/BTS-001/article.md#figura-1--mapa-mestre-digital) mostra onde esse transporte entra no percurso completo.

Além do áudio, existem solicitações de controle: consultar formatos, escolher configurações ou operar funções disponíveis. Esses pedidos não precisam ter o mesmo tipo de transferência que os dados de uma execução.

## O tempo reservado ao fluxo

A próxima nota não pode esperar indefinidamente por um espaço na conexão. Por isso, áudio USB costuma usar transferências **isócronas**: o host organiza oportunidades periódicas e reserva recursos para aquele fluxo. É uma organização para entregar dados a tempo, ainda com esperas e limites no percurso. [R1](#r1)

Em USB Full-Speed, a referência de quadro é 1 ms. Em High-Speed, cada microquadro dura 125 µs, ou um oitavo de milissegundo. Esses nomes descrevem a organização do barramento. Não são a duração de uma nota nem o tempo total entre a entrada e a saída da interface. O período de serviço do endpoint depende também de sua configuração; não basta ler “High-Speed” e concluir que todo endpoint recebe um pacote a cada 125 µs. [R2](#r2)

O pacote transporta amostras reunidas. Um **quadro de áudio** é outra coisa: um instante com uma amostra de cada canal. Num fluxo estéreo, um quadro de áudio reúne esquerda e direita. Usar a palavra “frame” para os dois sem distinguir o contexto é uma fonte de confusão.

## A reprodução precisa de dados antes de usá-los

A interface guarda dados recebidos para alimentar o DAC no ritmo de conversão. O computador também pode ter filas e buffers. É possível variar o momento em que um grupo chega sem fazer o DAC variar seus instantes da mesma maneira, desde que os dados continuem disponíveis e o controle funcione corretamente.

A reprodução precisa conciliar dois ritmos: o da troca de pacotes e o do conversor. Num modo assíncrono de áudio USB, a interface pode usar uma referência de áudio que não é simplesmente tirada dos quadros USB. A quantidade trocada precisa acompanhar essa taxa real; mecanismos de sincronização e, quando aplicável, informações de feedback ajudam nesse ajuste. O DAC pode seguir seu ritmo sem precisar seguir cada irregularidade de chegada, desde que continue recebendo os dados a tempo. [R3](#r3)

Transferência isócrona também faz uma escolha importante: não usa a repetição de uma transação com erro da mesma forma que uma transferência destinada a entregar todos os dados sem prazo de reprodução. Detectar um problema não garante recuperar aquele áudio a tempo. O resultado de uma perda depende do equipamento e do tratamento da falha; estalos e interrupções não identificam sozinhos sua origem. [R1](#r1)

## Para quem quer ir mais fundo

Num exemplo ideal com serviço a cada 125 µs e taxa de 48 kHz, chegam em média `48000 × 0,000125 = 6` quadros de áudio por oportunidade. Em estéreo com três bytes por amostra de 24 bits, isso representa 36 bytes de amostras. Se cada amostra ocupar quatro bytes, serão 48 bytes. São dados de áudio, sem contar o restante do protocolo.

A 44,1 kHz, a conta dá uma média de 5,5125 quadros de áudio por intervalo. Como os pacotes levam quantidades inteiras, a distribuição precisa variar ao longo do tempo para sustentar essa média — como repartir uma quantidade que não cabe igualmente em todas as entregas. Os relógios reais e a sincronização também participam do ajuste.

Nos endpoints isócronos High-Speed, o campo `bInterval` participa da definição do período de serviço: a relação usa potências de dois em unidades de microquadros. O valor um corresponde a um microquadro; outros valores não devem ser interpretados como a mesma condição. As regras dependem do tipo de transferência e da velocidade. [R2](#r2)

Esses números não substituem uma medição de latência. Antes e depois do pacote há captura, filas, processamento e reprodução. O caminho inteiro, e não apenas uma oportunidade de serviço, determina quando a nota chega ao ouvido.

## Próximos conteúdos

[Anterior: medir a qualidade de uma interface](../../season-01/BTS-010/article.md) · [Próximo: USB Audio Class](../BTS-012/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Esquemas conceituais e exemplos calculados; sem medições próprias.

### R1

USB-IF. [Universal Serial Bus Specification, Revision 2.0](https://www.alsa-project.org/files/pub/datasheets/usb/usb_20.pdf). Especificação de 2000, cópia pública: capítulos 5 e 9, transferências, endpoints e organização temporal. O recorte não descreve toda revisão posterior de USB.

### R2

Microsoft. [How to Transfer Data to USB Isochronous Endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Quadros, microquadros, período de serviço e configuração isócrona. Não generalizar um intervalo a toda a latência.

### R3

USB-IF. [USB Audio Devices Release 2.0, erratas e ECNs até setembro de 2026](https://usb.org/sites/default/files/Audio2_with_Errata_and_ECN_through_Sep_14_2026.pdf). Fluxos de áudio, domínios de clock e sincronização. Exemplos de contagem e bytes foram calculados pela Academy.
