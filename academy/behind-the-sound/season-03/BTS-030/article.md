# O limite físico da latência

> Se o computador fosse infinitamente rápido, ainda haveria espera entre tocar e ouvir?

<!-- BTS-030; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08; estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha em publication.md. -->

Dê um passo para trás em relação à caixa. Você não mudou buffer, driver ou processador, mas o som passou a viajar um pouco mais até o ouvido. Com velocidade aproximada de 343 m/s no ar a 20 °C, cada metro acrescenta cerca de 2,9 ms ao caminho direto.

Esse atraso continua existindo mesmo se o equipamento for muito rápido. Ele é um bom ponto de partida para pensar no “mínimo”: mínimo de qual percurso, com quais funções e terminando onde?

## O som ainda precisa atravessar o espaço

Três metros de propagação, nessa aproximação, correspondem a cerca de 8,75 ms. O valor vem de `distância/velocidade`; temperatura e condições do ar influenciam a velocidade. A NASA desenvolve essa dependência para um gás. [R1](#r1)

Isso não torna 8,75 ms uma recomendação para qualquer sistema digital. Trocar uma caixa distante por fones também muda o modo como você recebe o som, a mistura com o instrumento acústico e o ambiente. A distância explica uma parcela; não determina sozinha o conforto para tocar.

```mermaid
flowchart TD
    I["Sinal da execução"] --> C["Conversão quando necessária"]
    C --> P["Transporte e processamento"]
    P --> S["Reprodução elétrica e acústica"]
    S --> A["Caminho no ar até o ouvido"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#E6A04B,color:#F6F6F2;
    class I,S analogico;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** um percurso possível de monitoração. A última caixa representa som no ambiente, não sinal digital. Não se atribui uma duração universal a cada função.

## Uma conta rápida não produz informação futura

Se um algoritmo precisa observar 5 ms à frente, o áudio ao vivo precisa esperar que esse trecho exista. Uma CPU mais rápida pode reduzir o tempo das operações, mas não recebe a próxima palhetada antes de ela acontecer. O lookahead de um limitador oferece um exemplo documentado dessa troca entre antecipação e latência. [R2](#r2)

Em contrapartida, nem todo algoritmo precisa olhar adiante. Multiplicar a amostra atual por um ganho pode ser feito sem uma reserva deliberada de sinal futuro. Haverá tempo físico de execução e entrega, mas não uma espera obrigatória de vários milissegundos apenas porque o efeito é digital.

São limites diferentes: executar uma tarefa, esperar dados necessários e transportar o resultado. Melhorar um deles não elimina automaticamente os outros.

## O conversor também faz parte do projeto

Conversores reais podem conter filtros, modulação e mudanças de taxa internas. O PCM1808, por exemplo, mostra modulação e decimação antes da saída de amostras. [R3](#r3) Outra arquitetura pode organizar esse trabalho de outro modo.

Por isso, o intervalo entre amostras não é a latência de um conversor inteiro. A 48 kHz, esse intervalo é cerca de 20,83 µs; o dispositivo pode precisar de vários instantes de processamento e filtragem para apresentar sua resposta. Sem conhecer o componente e o modo, não há um número único a atribuir.

Também é necessário dizer o que significa “responder”: primeiro valor detectável, pico de um impulso ou atraso de uma faixa de frequências podem ser critérios diferentes. Um filtro pode mudar a forma do sinal, além de deslocá-lo.

## Para quem quer ir mais fundo

Uma previsão física começa pelas exigências que foram mantidas. Se o caminho inclui uma distância acústica d e um processo que precisa de T segundos futuros, essas necessidades não desaparecem com maior capacidade computacional. Só se somam diretamente quando são trechos consecutivos e não sobrepostos no modelo escolhido.

Outras esperas são escolhas da implementação: reunir grupos maiores, manter margem para pausas ou adaptar formatos. Há espaço para reduzi-las, mas isso deve ser demonstrado na arquitetura e depois na medição. Um resultado não pode ser chamado de limite físico de todo áudio apenas por ter sido o menor que um equipamento atingiu.

“Latência zero” também precisa de contexto. Pode nomear um caminho de monitoração que evita o computador, sem afirmar tempo fisicamente nulo. A pergunta que permite avançar é mais concreta: depois de reduzir uma espera, qual função ainda precisa acontecer antes que o som chegue?

## Próximos conteúdos

[Anterior: o que causa estalos e dropouts?](../BTS-029/article.md) · [Próximo: quanto de latência um músico consegue perceber?](../BTS-031/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Modelo de propagação e explicações físicas; sem medição própria ou mínimo universal proposto.

### R1

NASA Glenn. [Speed of Sound Derivation](https://www.grc.nasa.gov/www/k-12/BGP/snddrv.html). Dependência da velocidade em relação ao gás e à temperatura. As contas usam a aproximação declarada de 343 m/s.

### R2

Audacity. [Limiter](https://manual.audacityteam.org/man/limiter.html). Lookahead e espera do efeito. Os 5 ms são hipótese explicativa.

### R3

Texas Instruments. [PCM1808 datasheet, Rev. B](https://www.ti.com/lit/ds/symlink/pcm1808.pdf). Arquitetura de um ADC, sem extrapolar um atraso a todos os conversores.
