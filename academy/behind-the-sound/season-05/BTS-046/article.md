# Como funciona um delay digital?

> Onde fica uma nota enquanto esperamos sua repetição?

<!-- BTS-046; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Você toca uma nota curta e ouve outra um quarto de segundo depois. Para produzir essa repetição, o delay precisou conservar alguma coisa durante a pausa: os números que representam o sinal recebido.

A memória guarda uma sequência; a leitura recupera um ponto mais antigo. Enquanto a nova nota entra, uma parte do passado reaparece na saída. A distância entre escrever e ler determina o atraso.

## Uma volta pela memória

A 48 kHz, um quarto de segundo contém 12.000 amostras por canal. Para esse atraso, uma implementação pode ler o que foi escrito 12.000 posições antes. Ao chegar ao fim da área reservada, os índices voltam ao início e reutilizam espaço cujo conteúdo já pode ser substituído. É a ideia de um buffer circular.

Ele não precisa guardar a música inteira: precisa manter o trecho de passado necessário ao efeito. Duas sequências de 12.000 valores de quatro bytes ocupam 96.000 bytes, sem contar controles e margens da implementação. Esse cálculo ilustra memória para dois canais; não mede o consumo de um plugin.

Para ouvir uma repetição junto da nota original, somamos o caminho atrasado ao direto. A combinação de um sinal com uma cópia atrasada também pode alterar seu equilíbrio de frequências, principalmente quando as cópias ficam muito próximas. [R1](#r1)

```mermaid
flowchart TD
    I["Nota recebida"] --> D["Guardar e ler depois"]
    I --> S["Misturar direto e repetição"]
    D --> S
    D --> F["Reduzir retorno"]
    F --> N["Nova passagem futura pelo atraso"]
    S --> O["Saída"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o retorno foi aberto no desenho para mostrar uma passagem futura. No efeito, ele realimenta o caminho atrasado e produz novas repetições.

## Por que as repetições continuam

Uma única leitura atrasada produz uma cópia. Para obter outras, parte do sinal atrasado volta à entrada do atraso: feedback, ou realimentação. [R3](#r3) Se cada volta reduz a amplitude pela metade, uma nota isolada reaparece, nesse modelo simples, com metade, um quarto, um oitavo e assim por diante.

Filtros no retorno podem deixar cada repetição mais escura. Saturação e modulação podem transformá-la de outras maneiras. A cauda passa a contar a história dessas várias passagens; não é apenas uma coleção de cópias idênticas com volume menor.

A realimentação também pode sustentar ou aumentar a energia. No modelo ideal sem perdas adicionais, retorno de amplitude igual a um impede o decaimento; acima disso, ele cresce. Em um efeito real, filtros, limites e não linearidades alteram esse comportamento. A regulagem do retorno precisa ser entendida dentro daquele projeto.

## Entre duas amostras

E se o tempo escolhido cair entre duas posições da memória? A leitura precisa estimar um valor intermediário, operação chamada interpolação. Uma forma simples combina os dois vizinhos segundo a distância até cada um. Outras formas mudam a precisão e o custo. [R2](#r2)

Alterar o tempo enquanto o áudio toca também pode mudar a velocidade com que atravessamos o material guardado, produzindo uma variação de altura. Alguns projetos fazem transições entre leituras para evitar esse efeito; outros o exploram musicalmente. Mover o controle não tem uma consequência universal.

## Para quem quer ir mais fundo

O intervalo de uma repetição não é necessariamente a latência declarada do plugin. Um delay pode entregar imediatamente seu caminho direto e acrescentar uma repetição 250 ms depois. A espera faz parte do efeito desejado. Já uma espera imposta a todo o caminho para organizar o cálculo é outra questão, retomada em [BTS-054](../BTS-054/article.md).

Essa diferença evita concluir que qualquer plugin com uma cauda longa exige a mesma demora para começar a responder.

## Próximos conteúdos

[Anterior: compressor](../BTS-045/article.md) · [Próximo: reverberação](../BTS-047/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Memória e retorno calculados em modelos, sem medição de produto.

### R1

Julius O. Smith III. [Feedforward Comb Filters](https://www.dsprelated.com/freebooks/pasp/Feedforward_Comb_Filters.html). Soma do caminho direto e de uma cópia atrasada.

### R2

Julius O. Smith III. [Fractional Delay Filtering by Linear Interpolation](https://www.dsprelated.com/freebooks/pasp/Fractional_Delay_Filtering_Linear.html). Leitura de atrasos fracionários e efeito da interpolação.

### R3

Julius O. Smith III. [Feedback Comb Filters](https://www.dsprelated.com/freebooks/pasp/Feedback_Comb_Filters.html). Realimentação de um caminho atrasado.
