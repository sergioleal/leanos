# Como funciona um buffer de áudio?

> Por que guardar amostras ajuda o som a continuar, mas também pode fazê-lo esperar?

<!-- BTS-021; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Enquanto uma nota sai pelos fones, o computador prepara o que vem depois. Ele não precisa terminar todo esse trabalho exatamente no instante em que o DAC usa cada amostra. Há dados guardados entre uma etapa e outra. Esse espaço de memória é um **buffer**.

Na reprodução, esse buffer funciona como um pequeno estoque de áudio pronto. Enquanto a saída usa uma parte, o programa prepara a seguinte. Se houver uma demora breve, o que já está guardado pode manter o som. Na captura, ele guarda as amostras que chegaram até o programa poder retirá-las. O tamanho desse estoque e a rapidez com que ele é reposto começam a explicar tanto a continuidade quanto a espera.

## Guardar não é esperar encher tudo

Pense numa memória capaz de receber 512 quadros de áudio. Isso informa o limite de armazenamento, não que existam sempre 512 quadros à frente da amostra que você quer ouvir. Se, num exemplo ideal, há 96 quadros prontos antes dela e a saída consome 48 mil por segundo, esses dados à frente correspondem a 2 ms.

A conta descreve essa fila de reprodução, sob consumo regular. Não inclui conversor, plugin ou outras filas. Também não transforma qualquer buffer de capacidade 512 em uma espera de 2 ms: o valor veio da ocupação escolhida, não da capacidade máxima.

```mermaid
flowchart TD
    P["Programa prepara amostras"] --> B["Buffer: dados aguardam uso"]
    B --> D["DAC consome no ritmo do áudio"]
    C["Capacidade: quanto cabe"] -. "não determina sozinha" .-> O["Ocupação: quanto está à frente"]
    O -. "participa da espera" .-> B
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** capacidade e ocupação são propriedades do armazenamento, não duas etapas adicionais do áudio. O desenho mostra reprodução; na captura, o programa precisa retirar dados antes que falte espaço.

Um buffer circular reutiliza posições: depois de uma região ser consumida, ela pode receber áudio novo. A memória não precisa crescer durante toda a música. ALSA documenta essa organização e os estados de captura e reprodução. [R1](#r1)

## O tamanho que aparece na DAW

Em muitos programas, escolher 64 ou 128 amostras altera o tamanho de um grupo de trabalho ou uma configuração associada ao dispositivo. É necessário conhecer o significado daquela opção. O grupo entregue ao aplicativo, o período de serviço do hardware e a capacidade total de armazenamento podem ser diferentes; uma camada pode adaptar grupos de tamanhos distintos. [R2](#r2)

Para um grupo de N quadros à taxa fs, a duração do áudio é `N/fs`. A 48 kHz, 64 quadros cobrem aproximadamente 1,33 ms; 128 cobrem 2,67 ms. Em estéreo, cada quadro contém duas amostras, uma de cada canal: ter dois canais não dobra essa duração.

Diminuir o grupo costuma aumentar a frequência com que o programa precisa trabalhar. Se a saída espera novos dados com mais frequência, sobra menos margem para uma pausa inesperada. A documentação de callbacks do PortAudio destaca que esse trabalho deve evitar operações com duração imprevisível. [R3](#r3)

## A margem precisa estar disponível na hora certa

Um buffer de saída com áudio pronto pode sustentar uma pequena demora do produtor. Se ele ficar vazio antes de chegar material novo, a reprodução perde continuidade. Na captura, o problema correspondente é o acúmulo de áudio ainda não retirado até acabar o espaço livre.

Por isso, aumentar uma configuração pode fazer os estalos desaparecerem e também aumentar a espera sentida. Mas reservar mais memória sem mudar a quantidade mantida à frente não obriga esse mesmo aumento de latência. O comportamento depende de como o sistema usa o espaço.

A ideia de “buffer menor é sempre melhor” também deixa de fora a execução. Uma configuração que responde depressa e falha no meio da frase não oferece o mesmo resultado de uma configuração um pouco mais lenta que mantém o áudio contínuo.

## Para quem quer ir mais fundo

Num modelo de saída com q quadros à frente e consumo constante fs, `q/fs` expressa o tempo para consumir essa quantidade. O modelo supõe que a posição é conhecida e que não há outra etapa incluída implicitamente na contagem. Na prática, ponteiros, notificações e filas de outras camadas também precisam ser interpretados.

Essa organização também define quando o programa é chamado e até quando deve terminar. São perguntas próximas, mas a resposta pode mudar entre arquiteturas. Para chegar à ida e volta, siga o grupo: onde ele aguarda, quando pode ser usado e que tempos já entraram na conta? Multiplicar N/fs por um número fixo de buffers sem conhecer esse percurso pode contar demais ou deixar uma parte de fora.

## Próximos conteúdos

[Anterior: o que realmente é latência?](../BTS-020/article.md) · [Próximo: os ônibus do áudio digital](../BTS-022/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Contas ilustrativas, sem medição de dispositivo.

### R1

ALSA Project. [PCM interface](https://www.alsa-project.org/alsa-doc/alsa-lib/pcm.html). Buffer circular, posições e estados de reprodução e captura.

### R2

PortAudio. [Buffering, Latency and Timing Implementation Guidelines](https://github.com/PortAudio/portaudio/wiki/BufferingLatencyAndTimingImplementationGuidelines). Documento de implementação identificado como rascunho; usado para distinguir grupos da aplicação, do host e adaptação, sem generalizar tabelas antigas.

### R3

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Exigência temporal do processamento e operações de duração imprevisível.
