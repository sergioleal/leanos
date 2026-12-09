# Como funciona a modelagem de amplificadores?

> Como um programa pode responder à palhetada de maneiras diferentes?

<!-- BTS-049; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

A mesma regulagem de um amplificador pode entregar uma nota relativamente limpa quando você toca de leve e um som mais áspero quando aperta a mão. Abaixe depois o volume da guitarra: a distorção pode recuar, em vez de apenas ficar mais baixa.

Um modelo de amplificador precisa dar conta dessa relação entre o que entra e o que sai. Reproduzir só um equilíbrio fixo de graves, médios e agudos não explica essa mudança com a execução.

## Quando dobrar a entrada não dobra a saída

Um filtro linear mantém a proporcionalidade: se dobramos a entrada, dobramos sua contribuição na saída. Um estágio saturando pode se comportar de outro jeito. Seus trechos fortes crescem menos, o desenho do sinal muda e surgem frequências que não estavam presentes numa entrada de tom único.

Um modelo didático seria limitar os valores entre −1 e 1. Uma entrada de 0,5 sai como 0,5; uma entrada de 2 sai como 1. A proporção mudou. Aplicada a uma oscilação suave, essa regra achata seus extremos. Essa forma simples de clipping ajuda a entender a não linearidade, mas não descreve toda a resposta de um amplificador. [R1](#r1)

Além da transformação instantânea, importa o que o circuito vinha fazendo. Elementos que armazenam energia e interações entre estágios fazem a história recente participar da resposta. Modelar sistemas não lineares com memória é justamente uma das dificuldades estudadas na emulação de amplificadores. [R2](#r2)

```mermaid
flowchart TD
    I["Sinal e intensidade da execução"] --> M["Modelo do comportamento"]
    H["História recente do sinal"] --> M
    C["Regulagens representadas no projeto"] --> M
    M --> O["Saída com resposta à execução"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o modelo pode depender de nível, memória e controles. A presença de cada controle exige que o projeto represente seu efeito.

## Duas maneiras de chegar ao comportamento

Uma abordagem parte do circuito: descreve componentes e suas conexões por relações físicas, depois procura uma forma de calcular a evolução do sinal. Se a interação entre partes importa, é preciso representá-la em algum nível. Essa família costuma ser chamada de modelagem física ou baseada no circuito.

Outra abordagem observa entradas e saídas do equipamento e ajusta um sistema para aproximar essa relação. Ela pode aprender que uma palhetada forte produz uma transformação diferente da fraca sem reconstruir explicitamente cada resistor e válvula. É modelagem comportamental. A literatura também trata de caminhos intermediários, combinando conhecimento do circuito e ajuste por dados. [R3](#r3)

Essas descrições dizem como o problema é abordado. Não oferecem, sozinhas, uma classificação de fidelidade. Um modelo físico pode simplificar partes importantes; um modelo ajustado por dados pode falhar em situações pouco representadas nas gravações.

## O que os controles realmente controlam

Uma captura feita com graves, médios e agudos numa posição não fornece automaticamente a resposta de todas as posições possíveis. O projeto pode ter sido desenvolvido para cobrir várias regulagens, mas isso precisa fazer parte do modelo e dos dados ou relações que o sustentam.

Também é preciso perguntar onde a cadeia termina. Uma saída elétrica do amplificador e uma gravação de caixa com microfone representam caminhos diferentes. Se a captura já inclui a caixa, acrescentar outra simulação de caixa transforma novamente um som que já passou por essa resposta.

## Para quem quer ir mais fundo

A [IR](../BTS-048/article.md) é útil para uma resposta linear fixa, como uma aproximação de caixa e microfone em determinadas condições. O estágio que muda de distorção com o nível exige algo além dessa descrição fixa.

O nível de entrada também faz parte da comparação. Dar mais sinal a um modelo não linear pode mudar o timbre, assim como numa entrada analógica. Isso não autoriza confundir a saturação desejada do modelo com clipping já ocorrido no conversor da interface: um plugin recebe o áudio depois dessa conversão e não recupera automaticamente o que foi perdido nela.

## Próximos conteúdos

[Anterior: resposta ao impulso](../BTS-048/article.md) · [Próximo: Neural Amp Modeler](../BTS-050/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Modelo de clipping ilustrativo, sem captura, treino ou avaliação de equipamento.

### R1

Julius O. Smith III. [Memoryless Nonlinearities](https://www.dsprelated.com/freebooks/pasp/Memoryless_Nonlinearities.html). Modelo instantâneo e exemplo de clipping.

### R2

Alec Wright, Eero-Pekka Damskägg e Vesa Välimäki. [Real-Time Black-Box Modelling With Recurrent Neural Networks](https://dafx.de/paper-archive/2019/DAFx2019_paper_43.pdf). DAFx, 2019. Abordagens de modelagem e sistemas não lineares com memória; resultados do estudo não são testes da Academy.

### R3

Felix Eichas, Stephan Möller e Udo Zölzer. [Block-oriented Gray Box Modeling of Guitar Amplifiers](https://www.dafx.de/paper-archive/2017/papers/DAFx17_paper_35.pdf). DAFx, 2017. Modelo em blocos ajustado por dados; condições e resultados pertencem ao estudo.
