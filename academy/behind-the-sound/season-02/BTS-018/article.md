# USB × Thunderbolt × PCIe × I²S

> Como comparar transportes que ocupam lugares diferentes no caminho do áudio?

<!-- BTS-018; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você encontra USB, Thunderbolt, PCIe e I²S numa discussão sobre a interface “mais rápida”. Só que esses nomes podem ocupar lugares diferentes da mesma gravação. Uma interface pode usar I²S entre seus chips e USB para chegar ao computador. É como pré e potência num amplificador: entender a função de cada um vem antes de tratá-los como alternativas que se substituem.

A comparação útil começa com uma execução concreta: quantos canais precisam ser capturados, onde serão processados e por qual saída você vai se ouvir?

## Onde cada tecnologia entra

No áudio USB, a interface troca dados com o host por endpoints e transferências organizadas pelo controlador. Um grupo de amostras pode aguardar sua oportunidade de serviço e passar por filas antes e depois. Os detalhes foram apresentados em [BTS-011](../BTS-011/article.md). [R1](#r1)

Thunderbolt pode transportar PCIe entre controladores numa ligação externa. Nesse caso, a organização de acesso do dispositivo participa de outro caminho até os buffers do computador. Um periférico USB ligado a um dock, porém, não se transforma automaticamente nesse tipo de dispositivo. É necessário identificar a função realmente usada. [R2](#r2)

Uma interface PCIe interna usa a interconexão do computador e seu controlador. DMA pode movimentar dados para regiões de memória preparadas pelo driver, que ainda precisa coordenar o trabalho. Esse recurso não pertence exclusivamente a uma única família de ligação. [R3](#r3)

I²S costuma atuar entre circuitos, levando bits de amostras com referências de tempo. Ele não é, sozinho, uma conexão completa entre uma caixa externa e qualquer DAW. O processador que recebe esses dados ainda precisa decidir o que fazer com eles. [R4](#r4)

```mermaid
flowchart TD
    A["Amostras na origem"] --> U["Caminho de áudio USB"]
    U --> M["Buffers do computador"]
    A --> T["Thunderbolt com túnel PCIe"]
    T --> M
    A --> P["Caminho PCIe interno"]
    P --> M
    A --> I["I2S entre circuitos"]
    I --> L["Processamento ou outro transporte"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** os ramos comparam posições e percursos possíveis; não representam um aparelho que usa todos simultaneamente. O ramo I²S termina em outro ponto porque ele não define sozinho a conexão com o computador. Conversão e saída ficaram fora deste recorte.

## Compare os mesmos pontos

Se você mede uma interface da entrada analógica até a saída analógica, incluiu conversores e circuitos que não entram numa medida entre dois pinos de dados digitais. A diferença não pode ser atribuída inteira ao nome do transporte.

O mesmo vale para a monitoração. Uma interface pode oferecer mistura local; outra comparação pode estar ouvindo a entrada depois dos plugins na DAW. A primeira evita parte do percurso do computador. Medir as duas e concluir apenas “este cabo é mais rápido” deixaria a principal diferença escondida.

Também é preciso manter taxa, tamanho dos grupos, processamento e carga de trabalho sob condições comparáveis. Ouvir uma base já gravada e tocar através de um amplificador virtual não exigem a mesma resposta temporal da entrada.

## A capacidade disponível resolve qual problema?

Uma ligação com mais capacidade pode permitir mais canais, mais tráfego simultâneo ou outra configuração de formatos. Isso é uma vantagem concreta quando a capacidade anterior era um limite.

Se os mesmos dados já cabiam confortavelmente, aumentar a capacidade não informa quanto tempo cada etapa passa esperando. A formação dos grupos, o modo de serviço e o orçamento da aplicação podem continuar iguais. [BTS-019](../BTS-019/article.md) calcula um exemplo dessa diferença.

Da mesma forma, uma arquitetura com caminho de transporte diferente pode reduzir uma espera e manter outras. A taxa do barramento não altera automaticamente o atraso de um plugin ou o tempo de um filtro de conversão.

## O que uma comparação pode concluir

Uma comparação começa a ficar útil quando você consegue recontá-la: usamos estas entradas e saídas, com o mesmo projeto, taxa, driver e carga; nesse caminho, um conjunto respondeu assim e o outro, de outra maneira. A conclusão acompanha o que foi observado. Para estendê-la a toda uma família de interfaces, seria preciso evidência além daqueles dois casos.

Também é necessário distinguir desempenho médio e estabilidade. Uma sessão pode ter um tempo nominal pequeno e interrupções sob a carga real. Outra pode precisar de mais margem e permanecer contínua. O prazo e sua regularidade importam para tocar, além do menor número que aparece num painel.

## Para quem quer ir mais fundo

Uma comparação pode ser organizada por função, sem atribuir uma pontuação genérica:

| Tecnologia no recorte considerado | Onde atua | O que falta para descrever o rig |
| --- | --- | --- |
| Áudio USB | Entre dispositivo e host, com endpoints e transferências. | Conversão, filas, driver, programa e saída. |
| Thunderbolt com PCIe | Entre controladores, transportando transações de outro protocolo. | Dispositivo concreto, acesso à memória, driver e restante do áudio. |
| PCIe interno | Entre componentes do computador e a placa. | Controlador, buffers, notificações, processamento e conversão. |
| I²S | Entre circuitos que trocam amostras e referências locais. | Processador, conexão externa quando houver e reprodução. |

Os capítulos [BTS-013](../BTS-013/article.md), [BTS-014](../BTS-014/article.md) e [BTS-015](../BTS-015/article.md) detalham esses percursos. A tabela não torna os quatro níveis substitutos diretos.

Se o painel mostra um tempo e o teste físico encontra outro, a diferença merece investigação. Talvez não descrevam as mesmas fronteiras; talvez uma parcela tenha ficado fora da informação reportada. Subtrair os dois números cria uma pergunta sobre esse restante, não uma etiqueta automática dizendo “custo do USB” ou “do sistema operacional”.

## Próximos conteúdos

[Anterior: Áudio sobre Ethernet](../BTS-017/article.md) · [Próximo: Largura de banda não é latência](../BTS-019/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Esquemas conceituais e contas ilustrativas; sem medições próprias ou ranking de produtos.

### R1

Microsoft. [How to Transfer Data to USB Isochronous Endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Serviço periódico, intervalos e configuração de endpoints. Não é comparação medida entre interfaces.

### R2

Intel. [Thunderbolt Technology — Interconnect Technology Brief](https://www.intel.com/content/dam/doc/technology-brief/thunderbolt-technology-brief.pdf). Princípio de tunelamento de protocolos. Documento histórico, sem uso de suas taxas como panorama atual.

### R3

Linux Kernel. [Dynamic DMA mapping Guide](https://docs.kernel.org/core-api/dma-api-howto.html). Memória e coordenação de DMA. A presença dessa função não é tratada como garantia de latência ou exclusividade de PCIe.

### R4

NXP. [UM11732 — I2S bus specification, Rev. 3.0](https://www.nxp.com/docs/en/user-manual/UM11732.pdf). Escopo e sinais da comunicação entre circuitos. A comparação do artigo é arquitetural, não benchmark.
