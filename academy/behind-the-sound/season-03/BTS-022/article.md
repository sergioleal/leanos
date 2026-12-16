# Os ônibus do áudio digital

> O que uma espera pelo próximo ônibus ajuda a entender sobre os microquadros USB?

<!-- BTS-022; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você chega a um ponto logo depois da partida e precisa esperar o próximo ônibus. Chegar alguns segundos antes teria mudado bastante a espera, mesmo que o veículo andasse na mesma velocidade. Essa é a parte da comparação que interessa ao áudio: a rapidez da transferência e o momento em que ela pode acontecer são perguntas diferentes.

No USB, os dados não atravessam o cabo assim que uma amostra fica pronta, como se cada uma tivesse uma ligação particular. O host organiza transferências. Em determinados fluxos, existem oportunidades de serviço periódicas, como vimos no [áudio USB](../../season-02/BTS-011/article.md). [R1](#r1)

## A oportunidade tem um horário

Em USB High-Speed, um microquadro dura 125 µs, ou 0,125 ms. A configuração do endpoint determina seu período de serviço; não é correto atribuir automaticamente um pacote a cada microquadro a qualquer endpoint. O campo bInterval participa dessa definição. [R1](#r1)

Para enxergar apenas o efeito da espera, suponha um serviço ideal disponível nos instantes 0, 0,125 e 0,250 ms. Um grupo que fica pronto em 0,030 ms e pode usar a oportunidade de 0,125 ms espera 0,095 ms. Outro, pronto em 0,120 ms, espera 0,005 ms. A taxa dos bits não mudou entre os casos.

Esses instantes são construídos para a explicação. Um driver real precisa preparar solicitações com antecedência e atender às regras do controlador. Ficar pronto antes de um limite desenhado aqui não garante acesso àquela oportunidade num sistema real.

```mermaid
flowchart TD
    D["Grupo pronto"] --> E["Espera pela oportunidade prevista"]
    E --> T["Serviço da transferência"]
    T --> B["Dados recebidos e armazenados"]
    B --> R["Reprodução pelo clock do áudio"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o serviço periódico é apenas um trecho do percurso. A reprodução não usa a chegada de cada pacote como se ela fosse diretamente o clock do DAC. Os números do exemplo não são uma medição USB.

## Onde a comparação deixa de ajudar

A amostra não é um passageiro que precisa obrigatoriamente de um pacote próprio. Um pacote pode levar amostras de vários canais e instantes. A 48 kHz, seis quadros de áudio correspondem a 125 µs; isso não quer dizer seis microquadros USB.

Também não existe um ônibus físico que passa por todos os plugins. Os microquadros pertencem à organização USB; o tamanho de trabalho da DAW, o processamento e os buffers têm outras regras. Transportar uma metáfora para essas etapas sem verificar o mecanismo produziria uma explicação errada.

Se um grupo não entra numa oportunidade, esperar outra não significa necessariamente que o DAC já ficou sem áudio. Pode haver material suficiente no buffer de reprodução. Mas essa margem é limitada: se os dados necessários não chegarem antes do uso, o fluxo pode falhar. Nos modos isócronos Full-Speed e High-Speed, o host não repete a transação com erro como faria para buscar entrega confiável sem aquele prazo. [R2](#r2)

## Para quem quer ir mais fundo

A conta é a mesma de olhar o horário: quanto falta para a próxima oportunidade? Se T é o intervalo entre serviços e t é o tempo que passou desde o anterior até o grupo ficar pronto, falta `T - t`, para t entre zero e T. Isso supõe que ele poderá usar a próxima oportunidade e não precisa de preparação adicional. A conta cobre a espera desse modelo, não toda a nota até os fones.

Um endpoint High-Speed com bInterval igual a um tem período de serviço de um microquadro; os valores seguintes seguem potências de dois, segundo as regras desse tipo de endpoint. Isso já impede transformar 125 µs numa constante universal para toda a comunicação USB. [R1](#r1)

Números medidos em degraus ou próximos de múltiplos desse intervalo podem orientar uma investigação, mas não provam sozinhos onde ocorreu a espera. Para localizar a parcela, é necessário observar o controlador, as filas e as condições de medição. O ônibus ajuda a separar espera e velocidade; os detalhes do USB continuam pertencendo ao USB.

## Próximos conteúdos

[Anterior: como funciona um buffer de áudio?](../BTS-021/article.md) · [Próximo: o que existe ao redor do buffer?](../BTS-023/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Analogia limitada ao serviço periódico; horários hipotéticos.

### R1

Microsoft. [How to Transfer Data to USB Isochronous Endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Microquadros, configuração e período de serviço dos endpoints.

### R2

USB-IF. [Universal Serial Bus Specification, Revision 2.0](https://www.alsa-project.org/files/pub/datasheets/usb/usb_20.pdf). Capítulo 5: transferências isócronas, organização temporal e tratamento de erro. Documento já usado na Temporada 2; não representa toda revisão posterior de USB.
