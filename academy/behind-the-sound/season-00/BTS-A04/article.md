# Ganho, volume e níveis de sinal

> Por que baixar o volume depois de um estágio distorcido não devolve o sinal limpo?

<!-- BTS-A04; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Você aumenta o ganho de um pedal, percebe distorção e reduz o volume do amplificador. O som fica mais baixo, mas continua distorcido. Isso acontece porque **quanto o sinal é amplificado**, **onde ele encontra um limite** e **qual nível chega ao ouvinte** são questões relacionadas, porém distintas.

Estamos nos estágios elétricos entre a [saída do instrumento](../BTS-A03/article.md) e o alto-falante do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico).

## Entenda o limite antes dos decibels

Pense em ampliar uma imagem até ela ultrapassar as bordas de uma moldura. Reduzir depois a imagem já cortada não faz reaparecer o que ficou de fora. No áudio, aumentar o ganho pode pedir mais variação do que um estágio consegue fornecer; baixar um volume posterior deixa menor o resultado já alterado.

Na comparação, ampliar corresponde ao ganho; a borda corresponde ao limite do estágio; a folga até ela corresponde ao headroom, ou margem disponível. O recorte é uma imagem para o clipping. O circuito real pode limitar de modo gradual ou assimétrico: não é literalmente uma imagem retangular perdendo pedaços.

Musicalmente, isso explica por que um pedal pode distorcer mesmo com o volume final baixo. Se o recorte é indesejado, investigue o nível que chega **antes** da etapa que limita. Se é o efeito que você procura, controle também o nível enviado ao equipamento seguinte.

```mermaid
flowchart TD
    E["Sinal de entrada"] --> G["Estágio com ganho"]
    G --> L["Limite do estágio: pode ocorrer clipping"]
    L --> V["Controle posterior de nível"]
    V --> S["Próxima etapa"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** clipping é uma possibilidade, não uma etapa obrigatória. O controle posterior reduz o nível que recebe; não reconstrói a forma anterior.

## O que é e por que importa

**Ganho de tensão** compara a variação na saída à variação na entrada, sob condições definidas. Ganho 10 transforma 0,1 V em 1 V enquanto o estágio permanecer na região de operação considerada. Um controle chamado “volume” pode ajustar ganho ou atenuação em determinado ponto. O nome do botão não descreve sozinho o circuito. [R1](#r1)

**Nível de sinal** descreve uma magnitude com referência e método: tensão de pico, tensão eficaz ou um valor em decibels referido a uma tensão. **Volume percebido** envolve também amplificação, alto-falante, distância, ambiente e audição.

## Como funciona

### Os níveis não são todos intercambiáveis

| Categoria | Uso típico | Limite da classificação |
| --- | --- | --- |
| Microfone | Entrada de pré-amplificador de microfone. | Varia com sensibilidade e pressão sonora. |
| Instrumento | Captadores e entradas próprias para instrumento. | Não tem uma amplitude universal; depende da fonte e da execução. |
| Linha | Ligações entre equipamentos com níveis e impedâncias especificados. | Referência nominal não é o máximo permitido. |
| Alto-falante | Saída de potência para uma carga apropriada. | Não equivale a uma saída comum de linha. |

Além do nível, é necessário verificar impedância e capacidade elétrica da conexão. Um plugue que encaixa não torna as funções equivalentes. [R2](#r2)

### Headroom e clipping

**Headroom** é a margem entre um nível de referência ou de operação e o limite escolhido, usando a mesma grandeza e condições. **Clipping** ocorre quando o circuito deixa de reproduzir a excursão solicitada e limita partes do sinal. Alimentação, projeto, carga e configuração participam desse limite. [R3](#r3)

Distorção de um pedal pode ser intencional. Ainda assim, convém distinguir o efeito desejado da sobrecarga involuntária da entrada seguinte. Baixar o nível depois de um recorte reduz tanto o sinal quanto os componentes já produzidos pelo recorte; não desfaz a transformação.

### Gain staging

Distribuir níveis ao longo da cadeia é **gain staging**. O objetivo depende do uso: manter margem onde se deseja linearidade e controlar onde ocorrerá saturação intencional. Ganho excessivo no início pode sobrecarregar o estágio seguinte; sinal muito baixo pode precisar de amplificação posterior que também eleva ruídos existentes. Não há posição universal de botão que resolva todos os equipamentos. [R3](#r3)

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### A engenharia por trás: dB precisa de referência

Para uma relação de tensões, `GdB = 20 log10(Vsaída/Ventrada)`. Dobrar a tensão equivale a aproximadamente +6,02 dB. Isso não significa automaticamente dobrar o volume percebido nem a potência em qualquer carga.

`dBu = 20 log10(VRMS / 0,775 V)` e `dBV = 20 log10(VRMS / 1 V)`. Assim, +4 dBu corresponde a aproximadamente 1,23 V RMS; −10 dBV, a 0,316 V RMS. São referências comuns de linha, não regras para todo produto. Não compare números em dBu e dBV sem converter a referência. [R4](#r4)

Em uma senoide ideal, `VRMS = Vpico / √2`. Essa relação não vale para qualquer forma de onda. Quando a especificação usa RMS e o exemplo usa pico, precisamos converter antes de calcular uma margem.

### Exemplo prático: localizar a sobrecarga

Suponha um estágio ideal com entrada de 0,1 V de pico e limite simétrico de ±2 V. Com ganho 10, a saída solicitada é 1 V de pico. A margem até o limite é `20 log10(2/1) ≈ 6,02 dB`. Com ganho 30, a saída solicitada seria 3 V: o modelo atinge o limite.

Adicionar depois uma atenuação de dez vezes produz um sinal menor, mas ainda com a forma limitada. Para evitar o recorte nesse exemplo, seria necessário reduzir o sinal antes do limite ou o ganho desse estágio. Esses valores são **um modelo calculado**, não a medição de um pedal ou a regra de ajuste de um amplificador real.

## Mitos e equívocos comuns

**“+4 dBu é o máximo da entrada.”** É uma referência nominal em muitos sistemas. O máximo precisa estar na especificação do equipamento.

**“Se o volume final está baixo, nada está saturando.”** Um estágio interno pode atingir seu limite mesmo quando controles posteriores deixam o resultado baixo.

## O que aprendemos

Ganho é uma relação; nível precisa de referência; headroom descreve margem. Entender o ponto em que cada controle atua permite separar timbre intencional de incompatibilidade entre estágios.

## Próximos conteúdos

[Anterior: o sinal no cabo](../BTS-A03/article.md) · [Próximo: dentro do pedal](../BTS-A05/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Equações e exemplo numérico aplicados pela Academy; sem medição de equipamento.

### R1

Roland. [Inside a Guitar Amplifier – Part. 1](https://www.roland.com/uk/blog/inside-guitar-amplifier-part-1/), seção “The Preamp”. Estágios de ganho e posição funcional dos controles.

### R2

Yamaha / Brett Armstrong. [Understanding Basic Audio](https://www.yamaha.com/US/houseofworship/downloadables/Audio-System-How-to-Guides/understanding-basic-audio-updated.pdf), seções sobre console, pré e potência. Usado para distinguir funções, sem adotar regras gerais de dimensionamento elétrico.

### R3

Dennis Bohn / Rane. [Setting Sound System Level Controls](https://www.ranecommercial.com/legacy/note135.html), RaneNote 135, revisão de abril de 2005. Headroom, faixa dinâmica e distribuição de níveis; exemplos da fonte não são limites universais.

### R4

Shure. [Microphone Techniques for Recording](https://www.shure.com/en-US/docs/education/microphone-techniques-for-recording), discussão sobre decibels e referências de tensão. Usado para dBu/dBV; dBm é unidade referida a potência e não é intercambiável com elas.
