# O que é jitter temporal?

> Por que duas configurações com a mesma média podem se comportar de formas tão diferentes?

<!-- BTS-028; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08; estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha em publication.md. -->

Imagine receber uma base com o pulso bem firme. Agora imagine outra em que quase tudo está no lugar, mas alguns ataques chegam atrasados. A média dos intervalos pode ser parecida; tocar junto não será a mesma experiência.

Essa comparação ajuda a fazer uma pergunta sobre o sistema de áudio: o tempo observado se repete ou varia? A variação temporal costuma ser chamada de **jitter**, mas é preciso dizer o que estamos observando. Pode ser a chegada de um pacote, a execução de um trabalho ou o tempo entre uma ação e seu som. Não são a mesma medição.

## O relógio do conversor é outra observação

Na [Temporada 1](../../season-01/BTS-009/article.md), jitter apareceu nos instantes do clock de conversão. Aqui podemos estar medindo variações muito maiores, ligadas à entrega ou execução de grupos de dados.

Uma chamada do programa acontecer mais tarde não prova que o DAC mudou seus instantes de conversão do mesmo modo. Se já havia áudio pronto suficiente, o buffer pode absorver essa demora e manter a saída regular. Para saber se a variação chegou à escuta, precisamos observar o caminho correspondente, além do evento de software.

A orientação de callbacks do PortAudio trata justamente da necessidade de terminar o trabalho a tempo e evitar operações de duração imprevisível. [R1](#r1) O problema não se resume ao número médio de operações que a CPU consegue fazer.

## A média pode esconder a tentativa que falhou

Considere cem tempos fictícios de uma entrega: 99 duram 5 ms e um dura 15 ms. A média é 5,1 ms. Olhando só para ela, quase desaparece a entrega que demorou três vezes mais.

Se o prazo daquele trabalho fosse 8 ms, essa única entrega perderia o prazo. O exemplo não representa uma interface medida nem diz como a falha soaria. Ele mostra por que a média não responde à pergunta “todas as entregas ficaram prontas quando eram necessárias?”.

```mermaid
flowchart TD
    T["Tempos observados de um evento definido"] --> O["Ordenar e examinar a distribuição"]
    O --> M["Valor central"]
    O --> P["Tempos na parte mais lenta"]
    O --> X["Maior tempo observado e falhas"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** diferentes resumos da mesma coleção de tempos. O maior valor observado pertence à amostra; não é um limite garantido para todas as execuções futuras.

## O que os percentis acrescentam

Depois de ordenar as observações, podemos perguntar até onde chegam as mais rápidas e onde começam as mais lentas. Um percentil resume uma posição nessa coleção. A mediana, ou percentil 50, procura seu centro; percentis altos procuram a parte mais demorada.

É necessário declarar o método de cálculo, especialmente em coleções pequenas. O NIST explica que existem diferentes convenções de interpolação. [R2](#r2) Um número com muitas casas decimais não elimina essa escolha nem a falta de observações.

No exemplo das cem entregas, usando a posição de ordem `teto(p × n)`, o percentil 99 é o 99º valor: 5 ms. O máximo continua sendo 15 ms. Até um percentil alto pode deixar de mostrar a pior ocorrência; por isso vale registrar ambos, junto das falhas.

## Para quem quer ir mais fundo

Meça repetidamente o mesmo tipo de evento, com as mesmas fronteiras. Uma série de tempos de execução de software não deve ser misturada com medidas elétricas de ida e volta como se fossem uma única variável. O [método de loopback](../BTS-027/article.md) responde a outra pergunta.

Anote duração do ensaio, número de observações, carga e condições. Se algumas tentativas falharam e não produziram valor válido, elas precisam aparecer no relato. Excluí-las silenciosamente deixa a configuração parecer mais previsível do que foi.

Mesmo uma sessão longa sem falhas não demonstra um pior caso absoluto. Ela acrescenta evidência sob aquelas condições. Para estabelecer um limite garantido, seria necessário conhecer as regras e os limites do sistema, além do máximo que apareceu num conjunto finito.

Ao avaliar um rig, olhe para o tempo habitual e para aquilo que acontece nas exceções. A música continua enquanto o computador atravessa sua entrega mais lenta; a média não pode tocar as amostras que faltaram.

## Próximos conteúdos

[Anterior: como medir latência corretamente?](../BTS-027/article.md) · [Próximo: o que causa estalos e dropouts?](../BTS-029/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Coleção de cem tempos inteiramente hipotética; não é resultado do Lab.

### R1

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Trabalho sujeito a prazo e operações de duração imprevisível.

### R2

NIST / SEMATECH. [Engineering Statistics Handbook — Percentiles](https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm). Ordenação, percentis e diferenças de convenção. O exemplo usa explicitamente posição de ordem, não a interpolação padrão do manual.
