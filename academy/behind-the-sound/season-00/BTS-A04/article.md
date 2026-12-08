# Ganho, volume e níveis de sinal

> Por que baixar o volume depois de um estágio distorcido não devolve o sinal limpo?

<!-- BTS-A04; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

O som ganhou a distorção que você queria, mas ficou alto demais para tocar em casa. Você baixa o master do amplificador. O volume diminui; o drive continua.

Se uma gravação veio estourada, baixar o volume da reprodução não a torna limpa. Aqui acontece algo parecido: quando chega ao master, o sinal pode já ter sido transformado pelo drive. O controle diminui o que recebeu. Para entender por que *gain* e *volume* podem fazer coisas tão diferentes, precisamos encontrar cada um no caminho. [R1](#r1)

## Aumentar até onde?

Um estágio de amplificação pode receber um sinal pequeno e entregar uma versão maior dele. A relação entre o que saiu e o que entrou é o **ganho**. Se a tensão passou de 0,1 V para 1 V, houve ganho de tensão de dez vezes.

Só que esse aumento encontra um teto. Enquanto há folga, uma entrada maior pode produzir uma saída maior na mesma proporção. Perto do limite do circuito, a entrada continua crescendo e a saída já não consegue acompanhá-la: o topo da variação se achata ou é alterado de outra forma. Chamamos esse recorte dos picos de **clipping**. Ele muda o sinal, em vez de apenas fazê-lo soar mais alto. [R3](#r3)

Num pedal de drive, esse comportamento pode fazer parte do timbre desejado. Na entrada de um equipamento que você queria manter limpo, pode ser uma surpresa desagradável. O ouvido recebe o resultado das duas situações, mesmo que alguém diminua o volume mais adiante.

```mermaid
flowchart TD
    E["Sinal de entrada"] --> G["Estágio com ganho"]
    G --> L["Limite do estágio: pode ocorrer clipping"]
    L --> V["Controle posterior de nível"]
    V --> S["Próxima etapa"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o controle posterior recebe um sinal que pode já estar distorcido. Ele o torna menor sem retirar a distorção. O desenho não diz que todo circuito precisa atingir clipping.

A folga antes de chegar ao limite recebe o nome de **headroom**. Pense numa execução que está limpa quando você toca de leve, mas distorce nas palhetadas mais fortes. Esses picos estão encontrando o limite do estágio. Reduzir o sinal antes desse ponto pode criar a margem que faltava. O valor de headroom sempre depende do nível usado como referência e do limite considerado. [R3](#r3)

## Por que o botão de volume nem sempre limpa o som?

Um controle pode reduzir o sinal antes de um estágio que distorce ou depois dele. No primeiro caso, esse estágio recebe menos sinal e pode trabalhar com menos distorção. No segundo, o recorte já aconteceu: você ouve uma versão mais baixa do som distorcido.

Isso ajuda a entender tanto o master quanto o volume da guitarra. São controles em lugares diferentes. Baixar o volume do instrumento pode reduzir a entrada de um drive ou de um pré saturado; baixar um controle posterior pode apenas diminuir o resultado. A resposta exata depende do projeto e dos demais estágios.

As palavras no painel não padronizam o circuito. Dois amplificadores podem ter botões chamados *gain*, *volume* e *master* em posições e funções diferentes. Quando o comportamento importa, o manual e o diagrama do aparelho ajudam mais que o nome do botão.

## O sinal certo na entrada certa

A saída de um microfone e a saída que alimenta um alto-falante não têm a mesma função. A primeira pode precisar de bastante amplificação. A segunda já precisa fornecer energia para mover o alto-falante. Entre esses casos estão saídas de instrumento e de linha, destinadas a outras condições de conexão. [R2](#r2)

É comum uma interface ou mesa oferecer entradas diferentes para microfone, instrumento e linha. Isso permite receber fontes com níveis e impedâncias diferentes. O plugue pode até encaixar no mesmo lugar, mas o encaixe não garante compatibilidade. Uma saída de potência não deve entrar numa entrada comum de microfone, instrumento ou linha.

Também não existe uma tensão única para todo sinal de guitarra ou todo microfone. Captador, circuito, distância de captação e força da execução mudam o nível. Os nomes das categorias ajudam a escolher a ligação; as especificações informam o que cada entrada aceita.

Quando vários aparelhos estão ligados em sequência, é preciso cuidar desse nível em cada passagem. Esse trabalho costuma ser chamado de **gain staging**. Você pode ajustar um pedal para ter bastante drive e reduzir sua saída para não sobrecarregar o amplificador. Ou pode querer justamente aumentar essa saída e provocar distorção no pré. São decisões sobre dois lugares diferentes do caminho. [R3](#r3)

Mandar um sinal baixo demais também pode trazer dificuldade: se ele já vem acompanhado de ruído, aumentar o ganho depois eleva os dois. A regulagem procura um nível que sirva à próxima entrada e ao timbre desejado, em vez de adotar a mesma posição de botão para todos os aparelhos.

## Para quem quer ir mais fundo

Os decibels permitem expressar uma relação de tensões: `GdB = 20 log10(Vsaída/Ventrada)`. Dobrar a tensão dá aproximadamente +6,02 dB. A conta compara tensões; não significa dobrar automaticamente a potência em qualquer carga ou o volume percebido.

Quando o número indica um nível, precisamos de uma referência. Em **dBu**, ela é aproximadamente 0,775 V RMS; em **dBV**, 1 V RMS. As relações são `dBu = 20 log10(VRMS/0,775 V)` e `dBV = 20 log10(VRMS/1 V)`. Assim, +4 dBu equivale a cerca de 1,23 V RMS, e −10 dBV a 0,316 V RMS. São referências comuns de linha, não limites máximos universais. [R4](#r4)

Uma palhetada pode ter um pico alto e breve; uma nota mais sustentada pode manter energia por mais tempo sem atingir o mesmo pico. Olhar só o máximo deixa essa diferença de fora. O **RMS**, ou valor eficaz, oferece outra medida: numa resistência ideal, indica a tensão contínua que produziria a mesma potência média. Para uma senoide, `VRMS = Vpico/√2`. Se a forma do sinal mudar, a relação entre pico e RMS também pode mudar. Por isso, é preciso saber qual dos dois valores está na especificação.

Num exemplo ideal, uma entrada de 0,1 V de pico com ganho dez pede 1 V de pico na saída. Se o limite é ±2 V, ainda há aproximadamente 6,02 dB de margem. Com ganho trinta, a saída pedida seria 3 V, além do limite.

Reduzir dez vezes o sinal depois desse recorte só deixa menor a forma já limitada. Para evitar o clipping no exemplo, seria necessário reduzir a entrada ou o ganho antes de atingir o limite. Nenhum desses valores é uma medição de pedal específico.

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
