# Quanto processamento cabe em 125 µs?

> Esse intervalo pertence ao cabo USB ou é realmente o prazo do seu efeito?

<!-- BTS-059; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

O número 125 µs aparece na conversa sobre áudio USB e logo vira uma pergunta tentadora: quantos efeitos cabem ali? Antes de somar plugins, precisamos descobrir o que esse intervalo está marcando.

No USB High-Speed, um microframe dura 125 µs. É uma unidade da organização do barramento. O intervalo de serviço de um endpoint e a forma como o driver reúne transferências participam do caminho; não se deduz daí que todo plugin do computador seja chamado uma vez a cada microframe. A documentação de transferências isócronas da Microsoft distingue essas unidades e condições. [R1](#r1)

## O tempo da ligação e o tempo de trabalhar

A 48 kHz, seis amostras por canal representam 125 µs de áudio. Essa conta não prova que a interface entrega blocos de seis amostras ao programa. O host pode trabalhar com grupos maiores, adaptando o que recebe do caminho de transporte. [R2](#r2)

Uma nota pode atravessar a ligação em pequenos pacotes e chegar ao efeito dentro de um bloco reunido pelo host. O efeito recebe esse bloco; não acompanha necessariamente cada chegada no cabo. Para conhecer sua margem, precisamos localizar quando a entrada fica utilizável e até quando a saída deve estar pronta.

```mermaid
flowchart TD
    U["Microframe de 125 µs no barramento"] --> D["Driver e host organizam entregas"]
    D --> J["Janela efetiva para a tarefa"]
    J --> C["Custo da cadeia e coordenação"]
    C --> V["Conferir entrega e margem"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Relação conceitual:** as etapas não afirmam que uma chamada do host corresponda a um microframe. É necessário conhecer a implementação.

## Uma rampa com números abertos

Vamos supor uma arquitetura hipotética em que, dentro de um intervalo de referência de 125 µs, 35 µs já estejam comprometidos com outras parcelas conhecidas e não sobrepostas. Restam 90 µs para a tarefa estudada. Acrescentemos 10 µs de organização e etapas seriais que custem, por hipótese, 25 µs cada.

| Etapas adicionadas | Custo calculado da tarefa | Cabe nos 90 µs do modelo? |
| --- | --- | --- |
| Uma | 35 µs | Sim, com 55 µs de margem |
| Duas | 60 µs | Sim, com 30 µs de margem |
| Três | 85 µs | Sim, com 5 µs de margem |
| Quatro | 110 µs | Não, excede em 20 µs |

A terceira etapa cabe na conta, mas uma variação de mais de 5 µs já consumiria a margem. Uma rampa de carga real precisa observar essa variação, as entregas e as falhas a cada patamar. O ponto em que a soma média cruza uma linha não resume o limite de operação.

## Para quem quer ir mais fundo

A hipótese de parcelas conhecidas importa. Se um valor já inclui uma espera e depois ela entra de novo na soma, o orçamento fica errado. Se há sobreposição, somar todas as durações também não representa o percurso. O método precisa mostrar fronteiras e dependências.

Uma rampa conserva a configuração relevante e acrescenta trabalho de maneira documentada. A carga deve executar o processamento declarado, sem atalhos silenciosos ou resultados descartados pelo código de teste. Guias de microbenchmark tratam desses cuidados de otimização. [R3](#r3)

Mesmo depois de observar um patamar sem falhas, o resultado pertence à duração e às condições do ensaio. O modelo da tabela não mede um rig e não demonstra que três plugins reais cabem num microframe.

## Próximos conteúdos

[Anterior: custo de um plugin](../BTS-058/article.md) · [Próximo: custo da cadeia completa](../BTS-060/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Rampa calculada em cenário hipotético; nenhuma carga de áudio foi executada.

### R1

Microsoft. [How to transfer data to USB isochronous endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Frames, microframes e intervalos de transferência.

### R2

PortAudio. [Buffering, Latency and Timing Implementation Guidelines](https://github.com/PortAudio/portaudio/wiki/BufferingLatencyAndTimingImplementationGuidelines). Adaptação entre blocos do host e do cliente; documento em desenvolvimento.

### R3

Google Benchmark. [User Guide](https://google.github.io/benchmark/user_guide.html). Prevenção de otimizações que invalidam o trabalho medido.
