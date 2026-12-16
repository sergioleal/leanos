# Como testar uma interface de áudio?

> Que teste responde à dificuldade que você está sentindo ao tocar?

<!-- BTS-055; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

A voz chega limpa à gravação, mas parece atrasada no fone. Em outra sessão, a resposta é rápida e aparecem estalos. Chamar as duas situações de “problema na interface” esconde perguntas diferentes. O primeiro teste precisa descobrir o que queremos observar.

Para acompanhar uma guitarra com efeitos, interessa o caminho entre a entrada e a saída que você escuta. Para gravar uma fonte suave, pode interessar o ruído com aquele ganho de entrada. Para registrar um show, interessa a continuidade durante a apresentação. Um número não substitui os outros.

## Seguir o sinal que volta

Uma maneira de medir ida e volta é enviar um sinal pela saída da interface e recebê-lo numa entrada, usando uma ligação física adequada entre saída e entrada de linha, com níveis compatíveis. O programa compara o sinal enviado e o recebido. Assim, o caminho inclui os conversores presentes e os transportes de saída e entrada. É a proposta documentada pelo jack_iodelay. [R1](#r1)

O retorno precisa pertencer ao teste, sem criar um circuito de monitoração que se realimente. Uma ligação só dentro do software pode contornar o equipamento e responder a outra pergunta. Já a monitoração direta pode evitar justamente a cadeia de plugins que você pretendia avaliar.

```mermaid
flowchart TD
    G["Sinal de referência no programa"] --> O["Saída e conversão da interface"]
    O --> C["Ligação física de linha"]
    C --> I["Entrada e conversão da interface"]
    I --> R["Retorno ao programa"]
    G --> M["Comparar referência e retorno"]
    R --> M
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analog fill:#141416,stroke:#E8A34D,color:#F6F6F2;
    class C analog;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
    linkStyle 1,2 stroke:#E8A34D,stroke-width:2px;
```

**Percurso conceitual de loopback:** a medição pertence ao caminho completo desenhado. Não há resultado de bancada neste esquema.

Uma marca que volta 240 amostras depois, num fluxo a 48 kHz, corresponde a 5 ms. Essa conta ilustrativa converte uma distância temporal em outra unidade. Descobrir a distância exige um método de detecção; filtros e ruído podem dificultar a escolha do começo. [Como medir latência corretamente?](../../season-03/BTS-027/article.md) desenvolve essa parte.

## O teste precisa sobreviver à repetição

Imagine refazer a comparação depois de aumentar o buffer, mudar a taxa e ligar um limitador. Se o atraso mudou, qual alteração o causou? Mudar uma condição de cada vez permite acompanhar a relação. Depois, a configuração completa precisa ser observada como será usada.

| Pergunta | O que precisa acompanhar o registro |
| --- | --- |
| Quanto demora para voltar? | Pontos de entrada e saída, taxa, buffer aceito, método e compensação do host |
| O áudio permanece contínuo? | Carga, duração, canais, falhas e momentos em que ocorreram |
| Quanto ruído ou distorção aparece? | Caminho analógico, nível, ganho, carga, banda e ponderação da análise |

Guardar interface, firmware, driver, host e versões torna possível reconhecer se duas sessões usam as mesmas condições. Registrar também as tentativas que falharam impede que apenas o melhor número conte a história.

## Para quem quer ir mais fundo

Num teste de distorção em loopback, o gerador, a saída, a entrada e a análise participam do resultado. Uma limitação de qualquer um deles pode aparecer no total. Não se atribui o valor inteiro a um único conversor sem outras evidências. Banda e condições também entram nas definições de ruído e distorção. [R2](#r2)

Repetir uma medida muito parecida mostra consistência naquele procedimento. Não prova, por si só, que o valor esteja próximo do verdadeiro: uma compensação automática pode deslocar todos os retornos da mesma maneira. O teste precisa declarar se observa o percurso físico, a estimativa informada pelo driver ou o que restou depois da correção na sessão. [R3](#r3)

Para a dificuldade da voz no fone, essa distinção muda o diagnóstico. Uma gravação visualmente alinhada pode ter sido reposicionada pelo programa enquanto a pessoa ainda ouviu o atraso ao cantar.

## Próximos conteúdos

[Anterior: latência dos plugins](../../season-05/BTS-054/article.md) · [Próximo: USB e Thunderbolt](../BTS-056/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Método e conta ilustrativos; nenhum teste de interface foi executado nesta entrega.

### R1

JACK. [jack_iodelay — manual distribuído pelo Arch Linux](https://man.archlinux.org/man/jack_iodelay.1.en). Loopback físico e conversores incluídos.

### R2

Walt Kester / Analog Devices. [MT-003: Understand SINAD, ENOB, SNR, THD, THD+N and SFDR](https://www.analog.com/media/en/training-seminars/tutorials/MT-003.pdf). Definições e condições das métricas.

### R3

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Alinhamento e compensação no host.
