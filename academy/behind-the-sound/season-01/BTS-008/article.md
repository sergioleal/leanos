# 16, 24 ou 32 bits?

> O que o formato das amostras muda e por que ele não elimina todos os limites da gravação?

<!-- BTS-008; Behind the Sound; Temporada 1; versão 0.1; 2026-12-08;
estado Revisão editorial e técnica concluída; publicação direta autorizada. Ficha e histórico em publication.md. -->

Uma nota vai desaparecendo, mas a gravação ainda precisa representar seu final. Ao mesmo tempo, o próximo ataque pode ser muito mais forte. A quantidade de bits participa da maneira de guardar esses valores; o circuito analógico determina o que conseguiu chegar inteiro à conversão.

As duas coisas se encontram na gravação, mas não são a mesma capacidade. Um arquivo com mais espaço numérico não conserta automaticamente um microfone ou uma entrada que já distorceu.

## Mais valores para a mesma faixa

Um bit tem dois estados. Com mais bits, podemos formar mais combinações: oito bits dão 256; dezesseis dão 65.536; vinte e quatro dão 16.777.216. Num formato inteiro de faixa fixa, essas combinações permitem representar mais valores dentro da mesma faixa de amplitude. Cada bit adicional dobra a quantidade de códigos.

Uma amplitude real pode ficar entre dois valores disponíveis. Representá-la por um deles introduz uma diferença, o erro de quantização. Mais valores tornam esses intervalos menores no modelo ideal. Isso não quer dizer que as notas tenham sido divididas em quadrados audíveis, nem que um detalhe menor que um intervalo seja sempre impossível de representar ao longo da sequência. [R1](#r1)

O que você ouve depende também do comportamento desse erro. Num sinal que vai diminuindo, uma quantização sem os cuidados adequados pode criar padrões ligados à própria onda, em vez de apenas um sopro estável.

## Por que acrescentar um pouco de ruído pode ajudar?

O **dither** é um ruído controlado acrescentado antes de uma quantização. Ele pode evitar que o erro siga padrões do sinal, trocando distorções dependentes da entrada por um comportamento de ruído mais previsível. Não restaura o que já foi perdido e não remove o ruído do microfone. Resolve uma questão da representação. [R2](#r2)

Essa é uma razão para não pensar no menor passo numérico como uma porta que fecha e apaga qualquer som mais fraco. Com dither adequado, sinais pequenos podem continuar representados na sequência, acompanhados de ruído. O compromisso passa a envolver esse ruído, não um recorte simples de todo valor abaixo de um degrau.

## O que 32 bits float faz de diferente

Um inteiro de faixa fixa precisa caber nos códigos daquela faixa. No uso digital normalizado, 0 dBFS indica a referência de escala máxima; sinais menores aparecem em valores negativos de nível. Esse zero não é silêncio. É uma referência de amplitude digital, diferente de 0 dBu.

No formato **float**, de ponto flutuante, parte da representação guarda um valor e outra parte guarda sua escala. Isso permite representar valores muito grandes e muito pequenos sem manter o mesmo espaçamento absoluto em toda a faixa. O formato binário comum de 32 bits tem aproximadamente 24 bits de precisão significativa para valores normais, mas uma faixa de magnitude muito maior que a de um inteiro de 24 bits. [R3](#r3) Um rótulo que diga apenas “32 bits” é incompleto: pode indicar um formato inteiro, um float ou a largura usada para transportar dados. É preciso identificar qual deles está em questão.

Assim, um arquivo float pode guardar valores acima da referência convencional de 0 dBFS. Reduzi-los depois pode ser possível se as informações continuaram preservadas. Isso não significa que um pré-amplificador aceite tensão ilimitada ou que um conversor convencional passe a capturar além de seus limites por causa da escolha do arquivo. A documentação da Sound Devices distingue o formato de gravação da arquitetura necessária para explorá-lo. [R4](#r4) [R5](#r5)

```mermaid
flowchart TD
    I["Sinal na entrada"] --> A["Circuitos e ADC com limites"]
    A --> D["Dados preservados"]
    D --> N["Formato inteiro ou float"]
    N --> P["Processamento e arquivo"]
    A --> L["Se houve recorte, a forma já mudou"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    classDef erro fill:#141416,stroke:#E05A5A,color:#F6F6F2;
    class I analogico;
    class L erro;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
    linkStyle 0 stroke:#FF5A00;
    linkStyle 4 stroke:#E05A5A;
```

**Esquema conceitual:** escolher o formato posterior não desfaz uma falha anterior. O ramo vermelho é uma possibilidade de sobrecarga, não uma etapa normal de toda gravação. Alguns equipamentos usam vários caminhos de conversão para ampliar a faixa capturada; isso é uma característica do hardware.

## Captura, processamento e arquivo têm formatos próprios

Um ADC que entrega palavras de 24 bits não tem obrigatoriamente 24 bits de informação útil acima de todo ruído. Fonte, pré, conversor e referência elétrica impõem limitações reais. Guardar sua saída num arquivo maior preserva um formato; não prova uma melhora do circuito.

Na direção oposta, um processamento interno pode usar float mesmo que a captura tenha vindo de um ADC de formato inteiro. Há então três perguntas: como o sinal foi capturado, como os cálculos são feitos e como o resultado será armazenado ou entregue. A resposta de uma não substitui as outras.

## Para quem quer ir mais fundo

Um modelo conhecido estima a relação entre uma senoide em escala máxima e o ruído de quantização ideal por `SNR ≈ 6,02N + 1,76 dB`, com N bits. Para 16 bits, são cerca de 98,08 dB; para 24, 146,24 dB. A aproximação considera um modelo de erro e uma banda definida. Não é a faixa dinâmica garantida de uma interface nem a SNR de qualquer sinal real. [R1](#r1)

Em gravações float de ampla faixa, alguns projetos combinam conversores ou caminhos com ganhos diferentes. Precisam também de entrada analógica, processamento e transporte que preservem o resultado. O equipamento descrito pela Sound Devices é um exemplo; apenas selecionar “32-bit float” numa DAW ligada a outra interface não cria essa arquitetura. [R5](#r5)

Quando o destino exige um formato inteiro com menos precisão, a nova quantização precisa ser considerada na etapa apropriada, inclusive o dither quando aplicável. Não há benefício em tratar cada salvamento como uma ocasião para acrescentar ruído novamente, sem conhecer o fluxo de processamento e entrega.

## Próximos conteúdos

[Anterior: 44,1, 48, 96 ou 192 kHz?](../BTS-007/article.md) · [Próximo: o relógio do áudio digital](../BTS-009/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Walt Kester / Analog Devices. [MT-001: Taking the Mystery out of SNR = 6.02N + 1.76 dB](https://www.analog.com/media/en/training-seminars/tutorials/MT-001.pdf). Modelo de quantização, condições e limites da aproximação de SNR. Não é especificação de desempenho real.

### R2

Christopher Montgomery / Xiph.Org. [Digital Show and Tell — Dither](https://wiki.xiph.org/Videos/Digital_Show_and_Tell). Dither, erro dependente do sinal e representação de níveis pequenos. Não se generalizam as condições das demonstrações a todo sistema.

### R3

Steven W. Smith. [Floating Point (Real Numbers)](https://www.dspguide.com/ch4/3.htm). Representação por valor significativo e expoente; distinguir faixa de magnitude e precisão.

### R4

Sound Devices. [Understanding 32-bit Float](https://support.sounddevices.com/hc/en-us/articles/41709146697243-Understanding-32-bit-Float). Formatos inteiro e float. Afirmações comerciais de liberdade de ganho são limitadas à arquitetura específica, não a qualquer captura.

### R5

Sound Devices. [How is a 32-Bit Float File Recorded?](https://support.sounddevices.com/hc/en-us/articles/44084281511963-How-is-a-32-Bit-Float-File-Recorded). Entrada, múltiplos conversores, processamento, transporte e arquivo necessários no projeto descrito. Não é afirmação de exclusividade ou recomendação atual de produto.
