# Quanto custa o sistema operacional?

> O que existe entre o tempo do efeito isolado e o tempo do caminho real?

<!-- BTS-063; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

O efeito levou pouco tempo num teste isolado, mas demorou mais dentro da sessão. É tentador chamar a diferença de “custo do sistema operacional”. Só que, entre as duas situações, também mudaram o host, o movimento dos dados, as chamadas e a disputa com outras tarefas.

A diferença é uma pista de que o contexto importa. Para dar nome à causa, precisamos acompanhar o que aconteceu entre o instante em que havia trabalho pronto e o instante em que ele terminou.

## Trabalhar e esperar pelo trabalho

Uma tarefa de áudio pode estar pronta e ainda aguardar a CPU. Quando começa, pode ser interrompida. Também pode gastar tempo executando seu próprio código e serviços do sistema. Essas situações contribuem de maneiras diferentes para o tempo até a saída ficar pronta.

Um relógio de tempo decorrido continua avançando durante a espera; um contador de tempo de CPU da tarefa acompanha sua execução. A documentação de clock_gettime distingue esses relógios. [R1](#r1) Nenhum dos dois, sozinho, conta toda a história causal.

```mermaid
flowchart TD
    A["Trabalho disponível"] --> W["Possível espera por execução"]
    W --> P["Executar host e processamento"]
    P --> O["Saída pronta"]
    I["Interrupções e disputa por recursos"] --> P
    A --> T["Observar fronteiras e eventos"]
    O --> T
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Percurso conceitual:** o desenho localiza possibilidades de espera e execução. Não atribui uma porcentagem fixa ao sistema operacional.

## Uma subtração que ainda não explica

Suponha que um trecho isolado custasse 64 µs e o trecho observado no host, 92 µs. A diferença é 28 µs. São valores inventados para raciocinar, não resultados de um computador.

Esses 28 µs podem envolver trabalho adicional do host, cópias, medições com fronteiras diferentes, estado de memória, interrupções ou esperas. Mesmo em um teste bem controlado, a diferença entre duas médias não localiza cada contribuição. Primeiro precisamos manter comparável o trabalho; depois procurar evidências das parcelas.

Contadores de desempenho podem fornecer tempo de tarefa, trocas de contexto, instruções e outros eventos, conforme o suporte e o escopo configurados. O manual de perf stat documenta essas categorias. [R2](#r2) Uma troca de contexto registrada perto da falha pode ser uma pista; sua simples contagem não informa quantos microssegundos daquela falha ela causou.

## Olhar o sistema sem confundir a medida

Ferramentas de rastreamento ajudam a observar momentos de execução e interferência. No Linux, osnoise trata de interferências de tarefas e atividades do sistema, além de fontes ligadas ao hardware. [R3](#r3) O nome “ruído” aqui significa perturbação temporal da execução, não chiado no sinal de áudio.

Timerlat observa atrasos de despertar de uma tarefa após um temporizador e oferece rastreamento para investigar suas fontes. [R4](#r4) É útil para uma parte do diagnóstico. Ele não envia uma nota por uma interface, não mede seus conversores e não substitui a ida e volta física.

## Para quem quer ir mais fundo

A instrumentação também participa da máquina. Coletar eventos demais pode alterar as condições; a interpretação precisa considerar seu custo e o que a ferramenta deixa de ver. A própria documentação de osnoise distingue tempo observado e eventos rastreados, discutindo o trabalho de entrada e saída das interferências. [R3](#r3)

Comparar sistemas pede a mesma função musical, versões identificadas, caminho e carga declarados. Se mudar driver, host, tamanho de bloco e política de execução ao mesmo tempo, o teste passa a comparar configurações completas. Ainda pode ser útil, mas a conclusão precisa conservar essa fronteira.

## Próximos conteúdos

[Anterior: medir estabilidade](../BTS-062/article.md) · [Próximo: construir o sistema de latência mínima](../BTS-064/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Subtração ilustrativa; nenhuma ferramenta foi instalada ou executada no sistema.

### R1

Linux man-pages. [clock_gettime e clock_getres](https://man7.org/linux/man-pages/man2/clock_gettime.2.html). Tempo decorrido e tempo de CPU.

### R2

Linux perf. [perf stat](https://man7.org/linux/man-pages/man1/perf-stat.1.html). Eventos, contadores e escopos de observação.

### R3

Linux Kernel. [OSNOISE Tracer](https://docs.kernel.org/trace/osnoise-tracer.html). Interferências, observação e limites do rastreamento.

### R4

Linux Kernel. [Timerlat tracer](https://docs.kernel.org/trace/timerlat-tracer.html). Atrasos de despertar de tarefas; não é latência física de áudio.
