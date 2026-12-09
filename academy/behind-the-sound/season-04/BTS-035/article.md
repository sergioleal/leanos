# CPU mais rápida significa menor latência?

> Por que um computador que exporta depressa ainda pode responder mal quando você toca?

<!-- BTS-035; Behind the Sound; Temporada 4; versão 0.1; 2026-12-09; estado Pronto para publicação direta; revisão autoral e técnica concluída. Ficha em publication.md. -->

Um computador termina a exportação antes do outro. Você espera que ele também devolva a guitarra mais cedo pelos fones. Mas abre o mesmo projeto, mantém a configuração de áudio e encontra uma resposta parecida — ou estalos que não apareciam na outra máquina.

Exportar e tocar usam processamento, mas fazem perguntas diferentes. Na exportação, interessa quanto tempo o trabalho completo levou. Ao tocar, cada novo trecho precisa chegar a tempo, e o caminho inclui mais do que as contas do efeito.

## Terminar antes pode aumentar a folga

Suponha que uma tarefa tenha 1 ms para entregar o próximo resultado. Se seu trabalho leva 0,6 ms e passa a levar 0,3 ms, sobra mais margem. Isso pode permitir mais efeitos ou uma configuração com grupos menores, se o restante do sistema a sustentar.

Mas, se a reprodução libera os dados no mesmo ritmo e conserva as mesmas filas, essa folga não precisa virar automaticamente menos tempo entre tocar e ouvir. É como chegar cedo ao ponto: você fica mais seguro de pegar o ônibus, sem obrigá-lo a partir antes.

Para reduzir a resposta, alguma parcela efetiva precisa diminuir. A CPU mais rápida pode viabilizar essa mudança; a configuração e o restante do percurso ainda precisam acompanhá-la. A distinção entre latência solicitada e estimativas do fluxo aberto aparece na API do PortAudio. [R1](#r1)

```mermaid
flowchart TD
    C["Execução mais rápida do efeito"] --> M["Mais margem para a entrega"]
    M --> A["Manter configuração e aumentar folga"]
    M --> B["Tentar outra configuração suportada"]
    B --> V["Conferir estabilidade e tempo do percurso"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** possibilidades de uso da margem, sem prever um ganho de latência. Outra configuração só ajuda se puder ser mantida pelo conjunto.

## Duas médias iguais podem contar histórias diferentes

Imagine dez entregas com prazo de 1 ms. No modelo A, todas levam 0,2 ms. No modelo B, nove levam 0,1 ms e uma leva 1,1 ms. As médias são iguais: 0,2 ms. Mas só B perdeu o prazo de uma entrega.

Esses números foram escolhidos para mostrar a diferença; não são resultados de computadores reais. O ponto é que a entrega atrasada não pode usar a média para voltar no tempo. A [Temporada 3](../../season-03/BTS-028/article.md) apresentou distribuições e máximos observados justamente por isso.

Uma máquina pode fazer muitas operações por segundo e ainda enfrentar uma pausa ruim para aquela tarefa. Esperar CPU, disputar memória ou aguardar um recurso pode pesar mais que o trecho que ficou mais rápido.

## O número em GHz também tem contexto

A frequência informa ciclos por segundo. Ela não diz, sozinha, quantas instruções úteis um programa termina por ciclo, quantas operações pode agrupar nem quanto tempo fica esperando dados. Comparar só GHz entre projetos diferentes deixa essas partes de fora.

A frequência efetiva também pode variar com demanda, energia e condições térmicas. A documentação de controle de desempenho do Linux descreve esses ajustes e seus limites. [R2](#r2) O número anunciado não deve ser tratado como a velocidade sustentada de toda execução, em qualquer carga.

Para uma cadeia de efeitos, importa ainda como o software usa os núcleos e quais tarefas dependem umas das outras. Uma cadeia pesada pode encontrar um limite diferente do de muitas pistas independentes.

## Para quem quer ir mais fundo

Separe tempo de execução, tempo de espera e latência observada entre pontos físicos. Eles se relacionam, mas não são medidas intercambiáveis. O medidor de CPU do host também pode resumir uma grandeza diferente da ocupação total mostrada pelo sistema.

Uma comparação útil mantém projeto, taxa, grupos aceitos, versões dos efeitos, caminho e carga definidos. Registre também continuidade, duração da observação e falhas. O menor valor de uma tentativa e o tempo de uma exportação não demonstram sozinhos o comportamento do rig ao vivo.

Se a execução ficou mais curta e o tempo físico não mudou, há uma descoberta concreta: a mudança ganhou margem naquele ponto, enquanto outra parte continuou determinando a resposta. Para decidir o próximo passo, siga essa parte do caminho.

## Próximos conteúdos

[Anterior: processamento em tempo real](../BTS-034/article.md) · [Próximo: como utilizar múltiplos núcleos?](../BTS-036/article.md) · [Temporada 4](../README.md)

## Referências

Consulta: **2026-12-09**. Médias e prazos hipotéticos; sem comparação de CPUs reais.

### R1

PortAudio. [PaStreamInfo](https://files.portaudio.com/docs/v19-doxydocs/structPaStreamInfo.html). Estimativas para fluxo aberto e diferença em relação à latência solicitada. As contas do artigo são próprias.

### R2

Linux Kernel. [CPU Performance Scaling](https://docs.kernel.org/admin-guide/pm/cpufreq.html). Frequência, demanda e limites de energia e temperatura. Não é recomendação de ajuste de governor.
