# Como medir estabilidade em áudio digital?

> O que uma sessão sem estalos permite afirmar sobre a próxima apresentação?

<!-- BTS-062; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Uma passagem de som de cinco minutos termina sem problemas. Na apresentação, a sessão fica aberta por duas horas, os músicos trocam timbres e mais canais entram em uso. O primeiro resultado foi bom; ele apenas não cobriu tudo que veio depois.

Estabilidade precisa de uma situação e de um tempo de observação. Para um rig ao vivo, uma pergunta concreta seria: esta configuração mantém a função musical e entrega o áudio a tempo durante a carga prevista?

## Guardar a falha, não só o sucesso

O registro precisa conservar a duração, as mudanças de estado e as interrupções observadas. Importa distinguir falha na entrega do áudio, desconexão, travamento do aplicativo e um clique que já estava no arquivo ou foi criado por uma edição.

Se chegam mais dados de entrada do que o caminho consegue guardar, parte deles pode se perder. Se faltam dados prontos na saída, pode aparecer uma interrupção. Sistemas de áudio usam o nome xrun para ocorrências desse tipo; JACK oferece notificações e estatísticas relacionadas a elas. [R1](#r1) Esses registros ajudam a localizar o acontecimento; a escuta e a inspeção do áudio podem revelar problemas que um contador específico não cobre.

```mermaid
flowchart TD
    C["Configuração e carga identificadas"] --> O["Observar sessão e transições"]
    O --> T["Guardar tempos de entrega"]
    O --> F["Guardar falhas e momentos"]
    T --> R["Relacionar prazos e ocorrências"]
    F --> R
    R --> L["Concluir para duração e condições testadas"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Organização de evidências:** estabilidade não é deduzida apenas da menor latência ou da média do uso de CPU.

## Quase todas as chamadas ainda deixam algumas de fora

Considere mil durações inventadas: 990 chamadas de 80 µs e dez de 120 µs. A média é 80,4 µs. Se cada uma tivesse uma janela efetiva de 100 µs, dez chamadas excederiam o prazo, apesar da média confortável.

Ao ordenar os tempos, um percentil informa uma posição na coleção. Pela convenção de escolher a posição de ordem arredondada para cima, o percentil 99 desse exemplo é a observação 990: 80 µs. Ele descreve a parte de baixo da coleção, deixando dez observações acima. O máximo é 120 µs. Há outras convenções de estimativa; por isso o método usado deve acompanhar o número. [R2](#r2)

O percentil ajuda a resumir uma distribuição. Não substitui contar os prazos perdidos nem transforma os 99% em uma garantia sobre os 100%. A consequência no áudio também depende do ponto em que a entrega foi observada e do caminho restante.

## A sessão precisa incluir suas mudanças

Uma guitarra sustentada por muito tempo e uma troca de preset entre frases podem exigir coisas distintas. Uma medição que só conserva execução já aquecida pode deixar de fora a partida, o carregamento e a recuperação de uma conexão.

O método escolhe quais dessas condições pertencem ao uso pretendido e registra cada uma. Repetir sessões ou inicializações pode revelar variação que uma única execução não mostrou. Isso não obriga qualquer músico a criar uma bateria infinita de testes: a pergunta e a função musical delimitam a observação.

## Para quem quer ir mais fundo

É mais informativo registrar “zero falhas observadas em duas horas, com esta configuração e esta carga” do que apenas “estável”. Sem falhas observadas, a frequência de falhas não se torna matematicamente zero. Transformar essa ausência em uma estimativa exige hipóteses sobre o processo, inclusive sua repetição e dependência no tempo.

O maior atraso observado também é um máximo da amostra, não um limite provado para qualquer execução futura. O documento de estatísticas do JACK descreve o máximo desde a inicialização ou o último reset, mostrando por que a janela de coleta importa. [R1](#r1)

Quando o ensaio encontra uma falha, conservar seu momento permite procurar uma relação com troca de estado, perda de dispositivo ou demora na execução. Apagar essa tentativa para melhorar a tabela tiraria justamente a pista de que o diagnóstico precisa.

## Próximos conteúdos

[Anterior: oito amplificadores simultâneos](../BTS-061/article.md) · [Próximo: custo do sistema operacional](../BTS-063/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Distribuição sintética calculada; nenhuma sessão prolongada ou teste de estabilidade foi executado.

### R1

JACK. [statistics.h](https://jackaudio.org/api/statistics_8h.html) e [jack.h](https://jackaudio.org/api/jack_8h.html). Estatísticas de atraso, reset e notificação de xrun; não cobrem todo tipo de defeito audível.

### R2

NIST/SEMATECH. [Percentiles](https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm). Ordenação, interpretação e diferentes convenções de estimativa.
