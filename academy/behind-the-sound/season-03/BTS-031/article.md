# Quanto de latência um músico consegue perceber?

> Por que um atraso pode incomodar numa situação e passar despercebido em outra?

<!-- BTS-031; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08; estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha em publication.md. -->

Uma coisa é ouvir uma gravação. Outra é cantar e receber nos fones a própria voz, junto da voz que você já escuta pelo corpo e pelo ambiente. Outra ainda é bater numa superfície e esperar que um som eletrônico responda ao contato do dedo.

Nos três casos há som, mas as pistas são diferentes. O ouvido de quem está tocando conversa com o movimento, o tato e a expectativa de resposta. Por isso, a pergunta não cabe bem numa placa de “abaixo de tantos milissegundos, ninguém percebe”.

## Perceber não é apenas ouvir um eco

Você pode notar um timbre estranho antes de ouvir duas notas separadas. Quando versões parecidas do mesmo sinal se misturam, uma direta e outra atrasada, algumas frequências se reforçam e outras se enfraquecem. Uma voz pode parecer oca ou mudar de cor sem que o atraso seja identificado como um eco. O modelo de filtro pente desenvolve essa soma de um sinal com sua cópia atrasada. [R1](#r1)

Em outra situação, a queixa pode ser a resposta ao toque: o instrumento parece menos imediato, embora ainda seja possível manter a frase no tempo. Detectar uma diferença, preferir uma configuração e perder precisão numa tarefa são resultados distintos.

```mermaid
flowchart TD
    A["Execução e retorno ouvido"] --> T["Relação entre gesto e resposta"]
    A --> M["Mistura com som direto"]
    T --> E["Avaliação depende da tarefa e da pessoa"]
    M --> E
    C["Instrumento, fones e ambiente"] -. "mudam as pistas disponíveis" .-> E
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** fatores que participam da avaliação. Não é um modelo numérico da audição nem prevê um limiar individual.

## O que um estudo consegue mostrar

Jack, Stockman e McPherson estudaram onze músicos tocando um instrumento percussivo digital. Compararam atrasos acrescentados de 10 ms, 20 ms e um valor sorteado entre 7 e 13 ms por golpe, além da referência. A condição chamada de “zero” ainda tinha 0,8 ms de latência de base. [R2](#r2)

Com 20 ms ou com o atraso mudando a cada golpe, o instrumento recebeu avaliações de qualidade piores que a referência. Com 10 ms estáveis, não apareceu diferença estatisticamente significativa na maioria das escalas. Na tarefa com metrônomo, o erro médio de sincronização também não mudou significativamente entre as condições; outras medidas rítmicas podiam mudar. [R2](#r2)

É um resultado sobre esse instrumento, esses participantes e essas tarefas. Não demonstra que 10 ms sejam imperceptíveis para qualquer músico. Tampouco transforma uma ausência de diferença significativa em prova de equivalência. O contraste entre atraso estável e variável chama atenção para algo que uma média sozinha não descreve.

## O palco muda a pergunta

Uma guitarra ouvida por uma caixa distante já inclui propagação pelo ar. Fones mudam essa distância e a mistura com o som direto. Para um cantor, a voz que chega por outros caminhos continua presente; para um controlador eletrônico silencioso, a relação pode ser principalmente entre gesto, tato e som gerado.

Lester e Boley investigaram monitoração ao vivo com instrumentos e condições de escuta diferentes. O resumo público destaca a dependência do instrumento e do uso de monitores de palco ou intra-auriculares. [R3](#r3) A conclusão pertinente aqui é essa dependência de contexto; não se adotam limites numéricos do trabalho como garantia para outro rig.

## Para quem quer ir mais fundo

No modelo ideal de duas cópias idênticas, de mesmo nível e polaridade, um atraso de 1 ms produz o primeiro cancelamento em 500 Hz. A relação é `1/(2 × atraso)`. É uma conta de interferência entre cópias; uma voz real ouvida por condução corporal e fones não corresponde exatamente a esse modelo. [R1](#r1)

Para interpretar um estudo, procure o atraso efetivamente acrescentado, a referência, o instrumento, a tarefa, a forma de escuta, o número de participantes e a pergunta feita. “Você distinguiu?”, “qual prefere?” e “o ritmo mudou?” não medem a mesma coisa.

Ao avaliar sua execução, compare o mesmo caminho e observe também continuidade e regularidade. Uma frase pode continuar correta na gravação e ainda exigir mais esforço para tocar. Esse esforço merece ser levado a sério, sem transformar a experiência de uma pessoa num limite universal.

A próxima temporada entra no computador: como ele recebe essas tarefas, divide recursos e tenta entregar o próximo trecho antes que a música precise dele.

## Próximos conteúdos

[Anterior: o limite físico da latência](../BTS-030/article.md) · [Rever os caminhos de latência](../BTS-020/article.md) · [Temporada 3](../README.md)

A Temporada 4 começará com “Como um computador processa áudio?”. BTS-032 ainda está planejado, sem página nesta entrega.

## Referências

Consulta: **2026-12-08**. Resultados de terceiros com condições declaradas; sem teste perceptivo realizado pela Academy.

### R1

Julius O. Smith III. [Feedforward Comb Filters](https://ccrma.stanford.edu/~jos/pasp/Feedforward_Comb_Filters.html). Modelo de soma direta e atrasada; a conta de 500 Hz usa duas cópias ideais de mesmo nível.

### R2

Robert H. Jack, Tony Stockman e Andrew McPherson. [Effect of latency on performer interaction and subjective quality assessment of a digital musical instrument, 2016](https://andrewmcpherson.org/instrumentslab-data/data/andrew/jack_am2016.pdf). Desenho experimental, latência de base, avaliações e tarefa rítmica; onze participantes, sem limiar universal inferido.

### R3

Michael Lester e Jon Boley. [The Effects of Latency on Live Sound Monitoring, 2007](https://aes.org/publications/elibrary/elibrary-page/?id=14256). Consulta à ficha e ao resumo públicos; não se alegou leitura integral do artigo nem se extrapolaram seus números.
