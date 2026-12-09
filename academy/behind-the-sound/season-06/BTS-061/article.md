# Oito amplificadores virtuais simultâneos

> Por que oito caminhos independentes não viram automaticamente oito vezes a capacidade?

<!-- BTS-061; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Numa gravação com várias guitarras, cada pista pode ter seu amplificador virtual. Num instrumento dividido em caminhos, a mesma entrada pode alimentar modelos diferentes antes da mistura. Nos dois casos há trabalho que pode ser independente até o momento de reunir as saídas.

Isso abre uma possibilidade de execução simultânea. Mas o computador também precisa distribuir as tarefas, fornecer os dados e esperar que todas as partes necessárias terminem. Oito modelos carregados não provam que o host os dividiu entre oito núcleos.

## A última guitarra também precisa chegar

Se a mistura usa os oito caminhos, ela depende do último a ficar pronto. Um caminho rápido não compensa o atraso de outro apenas por terminar com muita folga. O desenho de processadores e conexões torna essas dependências visíveis, como exemplifica AudioProcessorGraph. [R1](#r1)

Imagine oito caminhos que custem 80 µs cada, mais 20 µs comuns para preparar e reunir o trabalho. Numa execução serial idealizada, o total é 8 × 80 + 20: 660 µs.

Se quatro trabalhadores puderem executar dois caminhos cada, em duas rodadas de 80 µs, o total idealizado cai a 180 µs, incluindo os mesmos 20 µs comuns. Com oito trabalhadores, seria 100 µs. Ainda não contamos custos adicionais de distribuição, sincronização ou disputa por memória. Estes são limites calculados para esse modelo, não medições nem previsões de uma máquina.

```mermaid
flowchart TD
    I["Oito caminhos prontos para calcular"] --> A["Trabalhador 1: caminhos 1 e 2"]
    I --> B["Trabalhador 2: caminhos 3 e 4"]
    I --> C["Trabalhador 3: caminhos 5 e 6"]
    I --> D["Trabalhador 4: caminhos 7 e 8"]
    A --> S["Reunir quando todos terminarem"]
    B --> S
    C --> S
    D --> S
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Distribuição hipotética de trabalho:** cada trabalhador calcula seus dois caminhos em sequência. Não é a topologia obrigatória do áudio nem uma capacidade implementada ou medida de um host.

## O que significa comparar oito modelos

O ensaio precisa dizer quais modelos, versões e regulagens estão ativos, em qual taxa, com quantos canais e qual material de entrada. Oito instâncias com silêncio e caminhos suspensos não representam oito guitarras soando. Uma entrada compartilhada e oito entradas diferentes também descrevem sessões diferentes.

Cada instância precisa conservar o estado que lhe pertence. Um amplificador com memória responde à sua própria história de entrada; compartilhar inadvertidamente esse estado alteraria a tarefa musical, não apenas sua velocidade. A relação entre resposta ao toque e memória foi desenvolvida em [Modelagem de amplificadores](../../season-05/BTS-049/article.md).

## Crescer sem perder a comparação

Uma leitura útil acompanha um, dois, quatro e oito caminhos com as mesmas condições declaradas. Para cada quantidade, registra tempo até a mistura pronta, carga observada e falhas. O número de tarefas de processamento realmente usado pelo host também faz parte da descrição.

O medidor geral do computador e o medidor de áudio podem representar grandezas diferentes. JACK, por exemplo, documenta seu indicador de carga em relação ao ciclo de processamento. [R2](#r2) Um valor agregado baixo pode coexistir com um caminho urgente sem margem suficiente.

## Para quem quer ir mais fundo

Os trabalhadores compartilham recursos como memória e caches. Por isso, medir um caminho isolado e multiplicar sua capacidade pelo número de núcleos deixa perguntas em aberto. Se um dos modelos demora mais, a distribuição de pares do exemplo também pode deixar parte dos trabalhadores esperando.

O dado decisivo para a mistura é o tempo entre os caminhos estarem disponíveis e o conjunto ficar pronto. O trabalho total em CPU ajuda a explicar uso de recursos, mas não substitui essa duração. As fronteiras de tempo foram discutidas em [BTS-058](../BTS-058/article.md).

## Próximos conteúdos

[Anterior: custo da cadeia](../BTS-060/article.md) · [Próximo: medir estabilidade](../BTS-062/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Escalabilidade calculada sob hipóteses ideais; nenhum teste de oito amplificadores foi executado.

### R1

JUCE. [AudioProcessorGraph](https://docs.juce.com/master/classjuce_1_1AudioProcessorGraph.html). Conexões e dependências; não é garantia de execução multicore.

### R2

JACK. [Controlling and querying JACK server operation](https://jackaudio.org/api/group__ServerControl.html). Definição de jack_cpu_load e ciclo de processamento.
