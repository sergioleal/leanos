# Largura de banda não é latência

> Por que uma conexão com mais capacidade pode continuar demorando quase o mesmo para devolver uma nota?

<!-- BTS-019; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

O anúncio de uma conexão destaca quantos gigabits ela transporta por segundo. Você liga a mesma interface, mantém o mesmo projeto e espera que a guitarra responda várias vezes mais depressa. Mas a capacidade de levar dados e o tempo entre tocar e ouvir respondem a perguntas diferentes.

Um ônibus maior pode levar mais gente sem passar mais cedo no ponto. A ligação de áudio também pode ganhar espaço para mais canais e manter certas esperas para reunir ou entregar cada grupo. Se havia uma fila por falta de capacidade, aumentá-la pode ajudar; se a espera vinha de outro lugar, ela pode continuar.

## Quanto passa e quando chega

Se oito microfones geram amostras continuamente, a ligação precisa carregar a quantidade produzida a cada segundo, incluindo os custos da comunicação. A capacidade de transporte ajuda a decidir se esses fluxos cabem.

Já a latência acompanha um evento ou trecho definido: quando a amostra ficou disponível, quanto esperou, por quais etapas passou e quando pôde ser usada. Mesmo uma transmissão muito curta pode ser precedida por uma espera maior.

Isso é visível no serviço periódico de áudio USB. Existe uma organização temporal além da rapidez dos bits na ligação. O endpoint, a configuração e o controlador participam do agendamento, como mostrado em [BTS-011](../BTS-011/article.md). [R1](#r1)

```mermaid
flowchart TD
    D["Grupo de dados já pronto"] --> E["Espera pela transferência"]
    E --> T["Transmissão dos dados"]
    T --> P["Outras etapas e esperas"]
    P --> S["Ponto de destino escolhido"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o recorte começa com o grupo pronto. Ele não inclui automaticamente o tempo de capturar ou formar esse grupo. Só se podem somar parcelas consecutivas sem contar o mesmo trecho duas vezes.

## Uma transferência dez vezes mais rápida

Considere um exemplo construído, sem representar uma interface ou protocolo real. Oito canais, com 48 quadros de áudio e três bytes por amostra, formam um grupo de 1.152 bytes. São 9.216 bits de dados úteis.

Se eles puderem ser serializados a 100 Mbit/s, essa parcela leva `9216/100000000`, ou 92,16 µs. A 1 Gbit/s, leva 9,216 µs. Até aqui, o aumento de dez vezes da taxa reduziu em dez vezes o tempo de transmissão calculado.

Agora suponha que o grupo já pronto aguarde 0,5 ms pela transferência e que outras etapas consecutivas acrescentem 2 ms. Mantendo essas duas parcelas iguais, o grupo alcança o ponto de destino em aproximadamente 2,592 ms no primeiro caso e 2,509 ms no segundo.

| Hipótese de taxa efetiva para os bits úteis | Transmissão calculada | Espera e demais etapas | Soma do recorte |
| --- | --- | --- | --- |
| 100 Mbit/s | 0,092160 ms | 2,5 ms | 2,592160 ms |
| 1 Gbit/s | 0,009216 ms | 2,5 ms | 2,509216 ms |

O que ficou dez vezes mais rápido foi uma parte pequena da viagem. Os 2,5 ms de espera e outras etapas continuaram ali, por isso o total mudou pouco. Os valores foram construídos para mostrar essa relação: começamos com o grupo pronto, sem cabeçalhos, codificação ou disputa de uma rede real. A tabela não mede a ida e volta de uma interface.

## Mais capacidade pode ajudar de outras maneiras

Se a ligação estava sobrecarregada, os dados podiam estar se acumulando. Aumentar sua capacidade pode diminuir essa espera ou permitir uma configuração antes inviável. Não seria correto concluir que largura de banda nunca afeta a resposta.

A pergunta é qual limite estava ativo. Se faltava capacidade, ela importa diretamente. Se os dados já cabiam e a espera vinha de outro ponto, a mudança de taxa pode deixar esse outro ponto praticamente intacto. Em PCIe, por exemplo, a documentação de desempenho distingue taxa nominal e movimento útil dos dados, com custos de transação e outras condições. [R2](#r2)

Um espaço de armazenamento maior também não quer dizer uma espera obrigatória para encher tudo. Pense no estoque de áudio pronto: a capacidade diz quanto cabe; a ocupação diz quanto já está guardado. Para conhecer a espera, precisamos saber como os dados são mantidos e liberados, não apenas o tamanho máximo da memória.

## O que observar ao tocar

Para comparar duas configurações, mantenha visíveis a taxa de amostragem, os canais, o processamento e os pontos de medição. Se uma usa monitoração direta e a outra atravessa plugins, a comparação mudou mais que o transporte.

Uma opção do programa também pode mostrar o tempo nominal de um grupo ou uma estimativa do caminho. O exemplo de 128 amostras a 48 kHz dá aproximadamente 2,67 ms de áudio naquele grupo. Ele não informa, sozinho, quantos grupos e outras parcelas estão entre entrada e saída. Os serviços de áudio distinguem percursos de captura, reprodução e ida e volta. [R3](#r3)

Estabilidade é outra observação necessária. Um caminho nominalmente curto que falha durante a execução não oferece a mesma experiência que um caminho contínuo. Para interpretar a falha, ainda é preciso localizar dados ausentes, prazos ou condições de processamento; o número da porta não faz esse diagnóstico.

## Para quem quer ir mais fundo

Na conta da transmissão, a pergunta é simples: se há L bits para enviar e a ligação entrega R bits úteis por segundo, quanto tempo leva? A divisão é `L/R`. Ela supõe que a transferência pode começar e continuar nessa taxa. Tudo o que acontece antes de começar ou depois de terminar precisa ser observado à parte.

Um pacote também pode aguardar sua vez; o receptor pode reservar margem antes de reproduzir; o algoritmo pode precisar de dados futuros. Em redes com requisitos temporais, sincronização e regras de tráfego procuram manter as entregas dentro de limites conhecidos. Elas tratam o problema de tempo, além da capacidade disponível. [R4](#r4)

Ao comparar duas portas, portanto, procure saber qual parte da resposta mudou. O ganho pode estar na quantidade de canais que cabem, na redução de uma fila ou no tempo entre tocar e ouvir. São resultados diferentes, mesmo quando todos aparecem no anúncio de uma conexão mais rápida.

## Próximos conteúdos

[Anterior: comparação dos transportes](../BTS-018/article.md) · [Rever o áudio USB](../BTS-011/article.md) · [Temporada 2](../README.md)

A Temporada 3 começará com “O que realmente é latência?”. O artigo BTS-020 ainda está planejado, sem página nesta entrega.

## Referências

Consulta: **2026-12-08**. Modelo numérico ilustrativo, sem medições próprias e sem simulação de um protocolo real.

### R1

Microsoft. [How to Transfer Data to USB Isochronous Endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Organização temporal do serviço isócrono. Os números do exemplo não foram atribuídos a USB.

### R2

AMD / Xilinx. [Understanding Performance of PCI Express Systems, WP350](https://docs.amd.com/api/khub/documents/4uw~7uS2eK5x7lKbNdxWlw/content). Taxa nominal, dados úteis e custos da implementação. Não usado como benchmark de interfaces de áudio.

### R3

Microsoft. [Low Latency Audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio). Percursos de captura e reprodução e participação de buffers. N/fs é distinguido da latência completa.

### R4

Avnu Alliance. [FAQs — deterministic networking](https://avnu.org/faqs/). Relação entre entrega dentro de limites temporais e sincronização. Sem prescrever uma configuração de rede ou um resultado medido.
