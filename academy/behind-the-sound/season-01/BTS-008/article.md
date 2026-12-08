# 16, 24 ou 32 bits?

> O que o formato das amostras muda e por que ele não elimina todos os limites da gravação?

<!-- BTS-008; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Uma nota vai desaparecendo, mas a gravação ainda precisa representar seu final. Ao mesmo tempo, o próximo ataque pode ser muito mais forte. A quantidade de bits participa da maneira de guardar esses valores; o circuito analógico determina o que conseguiu chegar inteiro à conversão.

As duas coisas se encontram na gravação, mas não são a mesma capacidade. Um arquivo com mais espaço numérico não conserta automaticamente um microfone ou uma entrada que já distorceu.

## Mais valores para a mesma faixa

Volte à ideia de uma régua com marcas: mantendo o mesmo comprimento, mais marcas permitem anotar medidas com intervalos menores. Num formato inteiro de faixa fixa, mais bits permitem mais valores dentro da mesma faixa de amplitude. Cada bit tem dois estados e dobra as combinações disponíveis: oito bits dão 256; dezesseis, 65.536; vinte e quatro, 16.777.216.

Uma amplitude real pode ficar entre dois valores disponíveis. Representá-la por um deles introduz uma diferença, o erro de quantização. Mais valores tornam esses intervalos menores no modelo ideal. Isso não quer dizer que as notas tenham sido divididas em quadrados audíveis, nem que um detalhe menor que um intervalo seja sempre impossível de representar ao longo da sequência. [R1](#r1)

O que você ouve depende também do comportamento desse erro. Num sinal que vai diminuindo, uma quantização sem os cuidados adequados pode criar padrões ligados à própria onda, em vez de apenas um sopro estável.

## Por que acrescentar um pouco de ruído pode ajudar?

A solução parece estranha à primeira vista: acrescentar um pouco de ruído. Esse ruído controlado é o **dither**, aplicado antes da quantização. Ele pode quebrar a ligação entre a forma do sinal e o padrão dos erros, trocando distorções ligadas à nota por um ruído mais previsível. O ganho está nessa mudança de comportamento, não em recuperar uma gravação já perdida ou limpar o microfone. [R2](#r2)

Essa é uma razão para não pensar no menor passo numérico como uma porta que fecha e apaga qualquer som mais fraco. Com dither adequado, sinais pequenos podem continuar representados na sequência, acompanhados de ruído. O compromisso passa a envolver esse ruído, não um recorte simples de todo valor abaixo de um degrau.

## O que 32 bits float faz de diferente

Um inteiro de faixa fixa precisa caber nos códigos daquela faixa. No uso digital normalizado, 0 dBFS indica a referência de escala máxima; sinais menores aparecem em valores negativos de nível. Esse zero não é silêncio. É uma referência de amplitude digital, diferente de 0 dBu.

O **float**, ou ponto flutuante, muda a maneira de escrever o valor: guarda uma parte significativa e uma indicação de escala. É a ideia de poder escrever uma quantidade como um número multiplicado por uma escala, em vez de usar sempre a mesma graduação absoluta. Assim, cabem valores muito grandes e muito pequenos. No formato binário comum de 32 bits, há aproximadamente 24 bits de precisão significativa para valores normais, com uma faixa de magnitude muito maior que a de um inteiro de 24 bits. [R3](#r3) Por isso, “32 bits” sozinho deixa uma pergunta aberta: é inteiro, float ou apenas o espaço reservado à transmissão?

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

Podemos perguntar quanta separação o modelo ideal oferece entre um sinal forte e o erro de quantização. Para uma senoide em escala máxima, sob as hipóteses do modelo, a estimativa é `SNR ≈ 6,02N + 1,76 dB`, com N bits. Ela dá cerca de 98,08 dB para 16 bits e 146,24 dB para 24. O cálculo ajuda a entender o efeito da precisão; o circuito real ainda tem ruído e limitações que essa conta não mediu. [R1](#r1)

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
