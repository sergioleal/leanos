# O que é processamento em tempo real?

> Por que terminar uma conta depressa pode não ser suficiente para tocar sem interrupções?

<!-- BTS-034; Behind the Sound; Temporada 4; versão 0.1; 2026-12-09; estado Pronto para publicação direta; revisão autoral e técnica concluída. Ficha em publication.md. -->

Uma partitura pode ficar pronta em poucos minutos e chegar tarde para a apresentação. A música precisava dela antes da entrada dos músicos. Em áudio ao vivo, acontece uma exigência parecida: o próximo trecho precisa estar pronto antes que a saída tenha de usá-lo.

É essa relação com um prazo que dá sentido a **tempo real**. O resultado precisa estar correto e disponível na hora necessária. Ser rápido em média é útil, mas não conta toda a história.

## O prazo vem do que está acontecendo na outra ponta

Enquanto você toca, a saída continua consumindo amostras. O sistema prepara novos dados para manter esse fluxo. Um buffer oferece margem, como vimos em [BTS-021](../../season-03/BTS-021/article.md), mas a margem é finita.

Suponha, apenas para o exemplo, uma entrega que precisa terminar em 1 ms depois de ser solicitada. Se a tarefa espera 0,4 ms e executa por 0,5 ms, termina em 0,9 ms. Se a espera cresce para 0,7 ms, a mesma execução de 0,5 ms termina em 1,2 ms. A conta do efeito não ficou mais lenta; o prazo foi perdido mesmo assim.

```mermaid
flowchart TD
    P["Entrega solicitada"] --> W["Espera por execução e recursos"]
    W --> C["Trabalho de processamento"]
    C --> E["Entrega antes do prazo"]
    C --> F["Entrega depois do prazo"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef erro fill:#141416,stroke:#E85B5B,color:#F6F6F2;
    class F erro;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** os dois resultados finais são alternativas. O prazo de 1 ms pertence ao modelo explicado, não a toda interface, buffer ou chamada de programa.

## Estar na frente da fila ainda pode não bastar

Uma tarefa pode precisar de um recurso que outra está usando. Para evitar que as duas modifiquem algo ao mesmo tempo, o programa pode usar uma trava. Enquanto ela não é liberada, o trabalho urgente espera.

É como o técnico do retorno precisar de uma chave que ficou com alguém ocupado em outra tarefa. Dar prioridade ao técnico não põe a chave na mão dele. Em sistemas com **herança de prioridade**, a tarefa que segura o recurso pode receber prioridade temporária para conseguir liberá-lo. O mecanismo é descrito na documentação de rt-mutex do Linux. [R1](#r1)

Para diminuir esse risco, o trabalho urgente precisa evitar dependências com espera imprevisível. O PortAudio orienta manter fora do callback operações que possam bloquear ou ter duração incerta, incluindo certas alocações e operações de entrada e saída. [R2](#r2)

## Previsibilidade não é tocar tudo num tempo idêntico

O trabalho pode variar e ainda caber dentro da margem necessária. O importante é que essa variação permaneça compatível com as entregas. Uma média bonita pode esconder uma pausa rara longa o suficiente para interromper o áudio.

Quando falamos em **determinismo temporal**, estamos interessados em limites de tempo previsíveis sob condições definidas. Isso é mais exigente que observar uma sessão sem falhas e declarar que ela nunca falhará. O maior tempo visto num ensaio é evidência daquele ensaio; um limite garantido exige conhecer outras condições do sistema.

Projetos como PREEMPT_RT procuram reduzir partes do kernel que impedem a execução de uma tarefa mais prioritária. [R3](#r3) Isso trata uma fonte de espera. Conversão, transporte, algoritmo e entrega continuam participando do caminho.

## Para quem quer ir mais fundo

Uma análise precisa separar quando o trabalho fica pronto para executar, quanto espera, quanto executa e quando o resultado é necessário. Esses pontos permitem interpretar o **tempo de resposta** da tarefa, sem confundi-lo com apenas o tempo de suas operações.

N/fs continua útil para saber quanto áudio existe num grupo. Mas o tempo disponível para uma tarefa depende de como a arquitetura agenda e mantém dados; não é automaticamente igual a esse número em todo sistema.

Uma exportação que demora mais pode apenas atrasar o arquivo pronto. Na escuta ao vivo, o dado que chega depois de sua hora já não cumpre a mesma função. O próximo capítulo investiga por que uma CPU mais rápida pode ajudar sem resolver todas essas esperas.

## Próximos conteúdos

[Anterior: o papel do sistema operacional](../BTS-033/article.md) · [Próximo: CPU mais rápida significa menor latência?](../BTS-035/article.md) · [Temporada 4](../README.md)

## Referências

Consulta: **2026-12-09**. Exemplo de tempos construído para a explicação; nenhuma execução medida.

### R1

Linux Kernel. [RT-mutex subsystem with PI support](https://docs.kernel.org/locking/rt-mutex.html). Bloqueio e herança de prioridade; não estabelece limite universal de áudio.

### R2

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Operações que podem bloquear ou ter duração imprevisível no callback.

### R3

Linux Kernel. [PREEMPT_RT — Theory of operation](https://docs.kernel.org/core-api/real-time/theory.html). Preempção, seções críticas e controle do trabalho pelo escalonador.
