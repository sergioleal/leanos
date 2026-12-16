# Como um computador processa áudio?

> O que muda nos números da gravação quando você liga um efeito?

<!-- BTS-032; Behind the Sound; Temporada 4; versão 0.1; 2026-12-09; estado Pronto para publicação direta; revisão autoral e técnica concluída. Ficha em publication.md. -->

Você desliga todos os efeitos e ouve a guitarra limpa. Aumenta um controle de ganho na DAW e ela fica mais alta. Carrega um delay e a nota volta depois. A tela pode mostrar caixas e botões familiares, mas o computador está fazendo essas mudanças com valores guardados na memória.

Uma amostra representa a amplitude do sinal num instante. O programa recebe sequências dessas amostras e calcula o que deve sair. O resultado volta à reprodução pelo caminho que já acompanhamos no [mapa da gravação](../../season-01/BTS-001/article.md#figura-1--mapa-mestre-digital).

## Um botão pode corresponder a uma conta simples

Considere um ganho ideal que multiplica cada valor por 0,5. Uma amostra de 0,2 vira 0,1; uma de −0,4 vira −0,2. A forma fica menor sem que o programa precise saber se você tocou um lá ou um acorde. Ele está operando sobre o sinal, não lendo uma partitura.

A **CPU** executa as instruções do programa: buscar valores, fazer operações e guardar resultados. A memória mantém as amostras e as informações necessárias ao efeito. Na prática, o trabalho pode ser organizado em grupos, como documentado pela função de processamento de blocos do JUCE. [R1](#r1)

É parecido com aplicar a mesma regulagem a uma sequência de fotos: você define a transformação, e o programa a aplica ao material. No áudio ao vivo há uma exigência adicional decisiva: o próximo trecho precisa ficar pronto enquanto você continua tocando.

```mermaid
flowchart TD
    E["Amostras de entrada"] --> M["Dados disponíveis na memória"]
    M --> C["CPU executa o processamento"]
    P["Parâmetros e estado do efeito"] --> C
    C --> S["Amostras de saída"]
    S --> R["Entrega para reprodução"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** parâmetros são as escolhas do efeito; estado é a informação que ele conserva entre etapas. Os blocos mostram funções, não chips obrigatoriamente separados.

## O delay precisa se lembrar da nota

Um ganho pode usar só o valor atual. Um delay precisa guardar algo que aconteceu antes. Para repetir uma nota meio segundo depois, ele conserva uma sequência e a lê mais tarde, misturando-a ao áudio atual conforme a regulagem.

Essa lembrança faz parte do **estado** do efeito. Filtros também podem usar valores anteriores e resultados de contas já feitas. O som que sai agora pode depender de um pequeno histórico, e não apenas da amostra que acabou de chegar. A descrição de sistemas por sua resposta ao impulso ajuda a estudar parte dessas relações. [R2](#r2)

Isso explica por que desligar um efeito, zerar sua memória e apenas parar de mandar novas notas não precisam produzir o mesmo resultado. Uma cauda de delay ou reverb pode continuar a partir do material que já estava guardado.

## Trabalho pronto e trabalho a tempo

Durante uma exportação, o computador pode levar mais ou menos tempo para terminar o arquivo, conforme o programa e suas opções. Ao tocar através de um plugin, a saída não espera a exportação acabar. Precisa receber o trecho seguinte antes de consumir o áudio disponível.

O programa costuma separar esse trabalho urgente da atualização do visor, da leitura de arquivos e de outras tarefas. A orientação do PortAudio para processamento por callback destaca justamente operações que podem bloquear ou levar tempo imprevisível. [R3](#r3) Uma conta pequena pode ser rápida; esperar um recurso ainda indisponível pode ser outra história.

## Para quem quer ir mais fundo

Podemos escrever o ganho ideal como `y[n] = g × x[n]`: x é a entrada, y é a saída, n identifica a amostra e g é o ganho. Esse modelo permite acompanhar cada mudança sem simular um pedal real. Se o valor exceder os limites de uma etapa posterior, aquela etapa ainda pode saturar; a multiplicação não torna a reprodução ilimitada.

Num delay ideal de 0,5 s a 48 kHz, guardar um canal exige 24.000 amostras. Com quatro bytes por valor, são 96.000 bytes, antes de outros dados do programa. A conta relaciona tempo e armazenamento; não mede o custo de um plugin.

Um efeito mais complexo combina operações, histórico e escolhas de algoritmo. Entender o que ele precisa calcular e guardar é o começo para investigar por que alguns projetos cabem com folga e outros perdem o próximo prazo.

## Próximos conteúdos

[Anterior: percepção de latência](../../season-03/BTS-031/article.md) · [Próximo: o papel do sistema operacional](../BTS-033/article.md) · [Temporada 4](../README.md)

## Referências

Consulta: **2026-12-09**. Contas ilustrativas, sem medição ou execução de efeito.

### R1

JUCE. [AudioProcessor — processBlock](https://docs.juce.com/master/classjuce_1_1AudioProcessor.html). Grupos de entrada e saída e processamento do bloco; exemplo de integração, não regra única de toda DAW.

### R2

Steven W. Smith. [The Scientist and Engineer’s Guide to DSP, capítulo 6](https://www.dspguide.com/CH6.PDF). Histórico, sistemas e resposta ao impulso. O delay e o ganho numéricos foram calculados pela Academy.

### R3

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Trabalho de áudio sujeito a prazo e operações de duração imprevisível.
