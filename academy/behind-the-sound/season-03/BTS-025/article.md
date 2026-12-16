# Frequências maiores reduzem a latência?

> Aumentar a taxa de amostragem faz o som chegar antes ou apenas dá mais trabalho ao computador?

<!-- BTS-025; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Um grupo de 128 quadros a 48 kHz cobre aproximadamente 2,67 ms de áudio. A 96 kHz, os mesmos 128 quadros cobrem 1,33 ms. Essa redução é real na conta: a saída consome o mesmo número de quadros em metade do tempo.

Ela ainda não diz que a guitarra vai chegar aos fones duas vezes mais cedo. Para isso, seria necessário que todo o caminho diminuísse na mesma proporção — e que o computador continuasse conseguindo entregar o áudio.

## O que foi mantido igual?

Quando você aumenta a taxa mantendo N fixo, encurta a duração do grupo. Se, em vez disso, mantiver o tempo do grupo, precisará de mais quadros. Um grupo de 144 quadros a 48 kHz e um de 288 a 96 kHz cobrem os mesmos 3 ms.

Isso explica por que a pergunta precisa incluir a configuração. A relação `N/fs` usa N como número de quadros e fs como taxa em quadros por segundo. Ela não depende do nome da interface. O que o hardware e o driver aceitam como grupo é outra condição a conferir. [R1](#r1)

```mermaid
flowchart TD
    F["Taxa de amostragem maior"] --> N["Com N fixo: grupo dura menos"]
    F --> W["Mais amostras por segundo"]
    N --> P["Entregas precisam acompanhar o novo ritmo"]
    W --> C["Mais trabalho em algoritmos por amostra"]
    P --> R["Resposta depende da execução estável"]
    C --> R
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** as duas consequências acontecem juntas sob as hipóteses indicadas. O desenho não prevê o desempenho de uma CPU nem o atraso total de uma interface.

## Nem toda espera é contada em amostras fixas

Um atraso definido como um número fixo de quadros diminui em segundos quando fs aumenta. Já um efeito configurado para esperar 5 ms de sinal futuro pode manter esses 5 ms e usar mais amostras para representá-los. O manual do limitador do Audacity exemplifica a relação entre antecipação e latência. [R2](#r2)

Conversores também podem mudar de modo ou de filtro conforme a taxa; transferências e filas têm sua própria organização. Não é seguro pegar o tempo completo medido em 48 kHz e simplesmente dividi-lo por dois para prever 96 kHz.

O intervalo básico de microquadro USB High-Speed, por exemplo, continua em 125 µs quando muda a taxa do áudio. O número de amostras e a configuração do fluxo podem mudar; a taxa do projeto não redefine a unidade temporal do barramento. [R3](#r3)

## O trabalho também chega mais depressa

Se o mesmo algoritmo executa a mesma quantidade de operações por amostra, dobrar fs dobra essa parcela de operações por segundo. Além disso, grupos de N fixo precisam ser atendidos com maior frequência. São consequências do modelo, não uma previsão de que a indicação de CPU dobrará exatamente.

Plugins podem mudar a implementação, usar taxas internas próprias e ter custos fixos por chamada. Um computador também pode enfrentar outras tarefas e pausas. O que importa ao tocar é terminar cada entrega antes de faltar áudio, como explica a orientação de processamento por callback do PortAudio. [R4](#r4)

A taxa maior pode, portanto, encurtar uma parcela e tornar a configuração instável. Se for necessário aumentar N para recuperar continuidade, parte da redução temporal pode desaparecer.

## Para quem quer ir mais fundo

Os valores abaixo mantêm apenas N igual a 128:

| Taxa | Duração nominal do grupo | Grupos por segundo, num modelo de grupos consecutivos |
| --- | --- | --- |
| 44,1 kHz | 2,902 ms | 344,53 |
| 48 kHz | 2,667 ms | 375 |
| 96 kHz | 1,333 ms | 750 |
| 192 kHz | 0,667 ms | 1.500 |

A última coluna é `fs/N`. Não é contagem de interrupções medida, nem exige que toda API chame o programa exatamente nesse ritmo. A tabela também não inclui um número suposto de buffers ou atraso de conversão.

A comparação útil registra taxa, N efetivamente aceito, percurso, efeitos e continuidade. Só então uma medição entre os mesmos pontos pode mostrar quanto a mudança reduziu a resposta daquele sistema. [BTS-027](../BTS-027/article.md) desenvolve esse método.

## Próximos conteúdos

[Anterior: por que o mesmo buffer gera latências diferentes?](../BTS-024/article.md) · [Próximo: latência reportada × latência real](../BTS-026/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Contas de duração e custo sob hipóteses; sem benchmark.

### R1

PortAudio. [PaStreamParameters](https://files.portaudio.com/docs/v19-doxydocs/structPaStreamParameters.html). Parâmetros de abertura e relação com os valores efetivos do fluxo. A tabela N/fs é cálculo da Academy.

### R2

Audacity. [Limiter](https://manual.audacityteam.org/man/limiter.html). Lookahead e latência; o exemplo de 5 ms não é configuração medida.

### R3

Microsoft. [USB Isochronous Endpoints](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). Microquadro e serviço; não confundir taxa de áudio com velocidade ou intervalo básico USB.

### R4

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Processamento com exigência temporal, sem extrapolar custo de um algoritmo para todo sistema.
