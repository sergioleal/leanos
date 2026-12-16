# Quanto custa executar um plugin?

> O que um tempo em microssegundos conta sobre o efeito que você quer usar?

<!-- BTS-058; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Um reverb parece leve no medidor da sessão, mas uma mudança de preset provoca uma interrupção. Uma distorção se comporta de outra maneira quando você liga o oversampling. O nome do plugin é o mesmo; o trabalho pedido a ele mudou.

Medir seu custo começa por escolher qual dessas situações queremos observar. O áudio correndo num preset já preparado, a abertura do efeito e a troca de estado durante a execução não são o mesmo acontecimento.

## Entre entrar e sair do cálculo

Para cronometrar o processamento de um bloco, marcamos o instante imediatamente antes de chamar o efeito e o instante depois que ele devolve o resultado. A diferença é um tempo decorrido naquele trecho. Um microssegundo, escrito µs, é um milionésimo de segundo.

Se a tarefa for interrompida para outra coisa usar a CPU, o relógio continua andando. Isso interessa quando a pergunta é “quando o bloco ficou pronto?”. Já um contador do tempo em que a tarefa efetivamente usou CPU responde a outra pergunta. O Linux oferece relógios com essas distinções; o Windows documenta QPC para medir intervalos de alta resolução. [R1](#r1) [R2](#r2)

```mermaid
flowchart TD
    I["Entrada e estado preparados"] --> A["Registrar instante inicial"]
    A --> P["Processar o bloco"]
    P --> B["Registrar instante final"]
    B --> R["Guardar duração e condição"]
    R --> D["Examinar repetições e extremos"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Fronteiras de uma medição:** o tempo inclui o que ocorrer entre as duas marcas. O desenho não isola automaticamente apenas as instruções do efeito.

## O valor que aparece mais e o que assusta

Considere cinco tempos inventados, em µs: 10, 11, 12, 11 e 36. A média é 16; o valor central da coleção ordenada é 11; o maior é 36. Todos descrevem a mesma coleção, mas chamam atenção para aspectos diferentes.

Para uma exportação longa, o trabalho acumulado pode ser central. Para entregar o próximo bloco ao vivo, uma chamada demorada pode importar mesmo quando as demais foram rápidas. Cinco observações são poucas para caracterizar ocorrências raras; o exemplo apenas mostra por que não podemos reduzir a pergunta a uma média.

A medição precisa manter bloco, taxa, canais, sinal, preset e modo de qualidade identificados. O silêncio pode acionar atalhos que uma nota sustentada não aciona. O estado guardado de um delay ou reverb também pode modificar o trabalho observado.

## Preparar e tocar são situações distintas

A primeira chamada pode encontrar dados ainda não disponíveis na memória próxima da CPU ou executar preparações que não se repetem do mesmo modo. Para estudar execução já aquecida, define-se um período inicial separado. Para estudar partida ou troca de preset, esses instantes precisam ser preservados, não descartados por conveniência.

O guia do Google Benchmark documenta aquecimento, repetições e modos de temporização. [R3](#r3) Ele ajuda a pensar a medição, sem fazer um teste isolado equivaler automaticamente à sessão de áudio real.

## Para quem quer ir mais fundo

O próprio relógio e a coleta dos dados acrescentam trabalho. Escrever cada medida num arquivo durante o caminho urgente pode perturbar aquilo que se quer observar. Comparar a instrumentação com e sem o processamento ajuda a avaliar esse efeito, desde que as duas condições tenham fronteiras equivalentes.

Uma duração por bloco deve vir com sua distribuição, quantidade de observações e condições. Dividir por amostras pode ajudar em comparações, mas não cria um custo universal por amostra quando há trabalho fixo por chamada ou algoritmos com outra escala.

E esse cronômetro ainda não mediu a espera intencional do algoritmo. Um efeito pode processar rapidamente um bloco que ficou guardado por lookahead. [BTS-054](../../season-05/BTS-054/article.md) explica por que tempo para calcular e latência acrescentada não são o mesmo número.

## Próximos conteúdos

[Anterior: processamento a 192 kHz](../BTS-057/article.md) · [Próximo: orçamento de 125 µs](../BTS-059/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Tempos de cinco chamadas são ilustrativos; nenhum plugin foi cronometrado nesta entrega.

### R1

Linux man-pages. [clock_gettime e clock_getres](https://man7.org/linux/man-pages/man2/clock_gettime.2.html). Relógios monotônicos, resolução e tempo de CPU de processo ou tarefa.

### R2

Microsoft. [Acquiring high-resolution time stamps](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps). QPC e medição de intervalos.

### R3

Google Benchmark. [User Guide](https://google.github.io/benchmark/user_guide.html). Aquecimento, repetições e temporização.
