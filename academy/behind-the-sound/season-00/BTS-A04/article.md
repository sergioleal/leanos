# Ganho, volume e níveis de sinal

> Por que baixar o volume depois de um estágio distorcido não devolve o sinal limpo?

<!-- BTS-A04; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Você aumenta o gain do amplificador até a guitarra ganhar corpo e distorção. Depois baixa o master para tocar em casa. O som fica mais baixo, mas o drive continua lá.

Esse comportamento diz algo sobre o lugar de cada controle. Um estágio já transformou o sinal; outro, mais adiante, reduziu seu nível. Baixar o segundo não desfaz o que o primeiro fez. [R1](#r1)

## Onde a distorção começou

Enquanto um estágio trabalha de forma aproximadamente linear, aumentar a entrada produz um aumento proporcional da saída. Se ele recebe mais sinal do que consegue reproduzir, essa proporção se perde e a forma da onda muda. Quando os picos são recortados por esse limite, ocorre **clipping**.

Um pedal de drive pode fazer isso de propósito. A sobrecarga da entrada seguinte, porém, pode acrescentar uma distorção que você não estava procurando. Ambas podem existir com o volume final baixo. [R3](#r3)

```mermaid
flowchart TD
    E["Sinal de entrada"] --> G["Estágio com ganho"]
    G --> L["Limite do estágio: pode ocorrer clipping"]
    L --> V["Controle posterior de nível"]
    V --> S["Próxima etapa"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** um controle depois do limite reduz o sinal que recebe, incluindo a distorção já produzida. O clipping é uma possibilidade de operação, não uma etapa obrigatória de todo circuito.

**Ganho** compara entrada e saída. Se 0,1 V vira 1 V, o ganho de tensão é dez vezes, desde que o estágio consiga operar nessas condições. **Headroom** é a margem entre um nível de referência ou de uso e o limite escolhido. Quanto mais os picos se aproximam desse limite, menor a folga para passar sem alteração. [R3](#r3)

“Volume” é um nome de painel, não um endereço fixo no circuito. O botão pode controlar ganho ou atenuação em diferentes posições. É por isso que dois aparelhos com os mesmos nomes de controle nem sempre respondem da mesma maneira.

## Cada entrada espera uma coisa

O sinal de um microfone pode precisar de bastante ganho antes de seguir adiante. O de um instrumento depende do captador, da eletrônica e da execução. Uma saída de linha foi feita para outra ligação entre equipamentos. A saída destinada ao alto-falante já fornece potência à carga. Essas categorias ajudam a escolher a conexão, mas não estabelecem uma tensão universal para toda fonte. [R2](#r2)

Além da amplitude, importa a relação entre as impedâncias, discutida no [artigo sobre cabos](../BTS-A03/article.md). Um conector que encaixa não garante que a entrada aceite o nível ou a função daquela saída.

Se a guitarra começa limpa e distorce depois que um pedal é ligado, vale perguntar o que mudou na entrada seguinte. O drive pode estar no próprio pedal, na entrada do amplificador ou em ambos. A posição dos botões, sozinha, não revela isso.

## Distribuir o ganho pela cadeia

Em áudio, **gain staging** é o cuidado com os níveis ao longo do percurso. Onde se deseja um som limpo, é preciso preservar margem. Onde se deseja saturação, interessa controlar como ela acontece e quanto sinal sai dali.

Um nível muito alto pode sobrecarregar a próxima etapa. Um sinal muito baixo pode exigir ganho posterior que também torna mais audível o ruído que já o acompanha. Não existe uma posição universal de botão que resolva os dois casos. [R3](#r3)

Na prática, separar o timbre do nível ajuda: você pode gostar da distorção de um pedal e ainda precisar reduzir sua saída para alimentar bem o amplificador. Ou pode querer que ele empurre o pré e participe da distorção ali. São escolhas diferentes, embora o volume ouvido ao final possa ser parecido.

## Para quem quer ir mais fundo

Uma relação de tensões pode ser expressa em decibels: `GdB = 20 log10(Vsaída/Ventrada)`. Dobrar a tensão equivale a aproximadamente +6,02 dB. Isso não significa, por si só, dobrar a potência em qualquer carga ou dobrar o volume percebido.

Quando o número descreve um nível, precisamos da referência. Em dBu ela é aproximadamente 0,775 V RMS; em dBV, 1 V RMS. Assim, `dBu = 20 log10(VRMS/0,775 V)` e `dBV = 20 log10(VRMS/1 V)`. +4 dBu corresponde a cerca de 1,23 V RMS; −10 dBV, a 0,316 V RMS. São referências comuns de linha, não o máximo obrigatório de qualquer entrada. [R4](#r4)

RMS é o valor eficaz. Para uma senoide ideal, `VRMS = Vpico/√2`; outras formas de onda podem ter outra relação. Uma margem calculada em valores de pico não deve ser comparada diretamente a um limite RMS sem essa atenção.

Suponha um estágio ideal com entrada de 0,1 V de pico e limite simétrico de ±2 V. Com ganho dez, a saída solicitada é 1 V de pico: há cerca de 6,02 dB de margem. Com ganho trinta, seriam solicitados 3 V e o modelo atingiria o limite.

Atenuar dez vezes depois desse recorte deixa menor uma forma já limitada. Para evitar o recorte, seria necessário reduzir o sinal antes do limite ou o ganho desse estágio. O exemplo é calculado; não representa um pedal específico.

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
