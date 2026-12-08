# O que acontece dentro de um pedal analógico?

> Como um pequeno circuito pode filtrar, amplificar ou distorcer o sinal do instrumento?

<!-- BTS-A05; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você encontra uma regulagem de drive que deixa a guitarra mais áspera, com as notas parecendo durar mais. Só que o volume ficou alto. Ao baixar a saída do pedal, o som diminui sem perder aquele caráter.

É a mesma guitarra, tocada com a mesma força, mas o circuito mudou a maneira como os picos e a sustentação chegam à saída. Baixar o último controle deixa você ouvir essa transformação mais baixo; não desfaz o que aconteceu dentro do drive.

## Por dentro de um drive

O sinal da guitarra é uma tensão que varia enquanto você toca. Dentro do pedal, essa variação passa por circuitos que podem aumentá-la, mudar a proporção de graves e agudos ou limitar seus picos. Num caminho de áudio analógico, isso acontece eletricamente, sem converter primeiro o sinal em números.

Num estágio que trabalha de forma aproximadamente linear, uma palhetada mais forte produz uma saída proporcionalmente maior. Quando ele se aproxima dos limites, a saída pode parar de crescer na mesma proporção. Os picos ficam alterados e aparecem novas frequências no sinal. É parte do que ouvimos como distorção. [R4](#r4)

Essa mudança também pode reduzir a diferença de intensidade entre o começo forte de uma nota e o que vem depois. O ataque parece menos destacado, e a nota pode dar a impressão de sustentar de outra forma. A quantidade de sinal recebida e a regulagem determinam o quanto isso acontece.

O controle de saída age mais adiante: torna menor ou maior o sinal já transformado. Por isso, dois ajustes com volume final parecido podem ter distorções muito diferentes, como vimos em [BTS-A04](../BTS-A04/article.md).

```mermaid
flowchart TD
    E["Entrada"] --> C["Acoplamento e adaptação"]
    C --> F["Filtros e estágio de efeito"]
    F --> N["Controle de nível e saída"]
    A["Alimentação"] -. "energia para os estágios ativos" .-> F
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1,2 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o sinal entra, é recebido pelo circuito, passa pelas funções do efeito e segue para a saída. A fonte fornece energia; não é mais um trecho pelo qual a nota precisa passar. Um pedal real pode combinar ou distribuir essas funções de outra maneira.

O botão de tonalidade permite perceber outro trabalho do circuito: algumas partes do som ganham destaque enquanto outras recuam. Os **filtros** fazem mudanças desse tipo. Num passa-altas, os graves são reduzidos em relação às frequências mais altas; num passa-baixas, acontece o contrário. O nome conta qual lado passa melhor. [R3](#r3)

Se o filtro reduz graves antes da distorção, o estágio que distorce já recebe menos graves. Se vem depois, recebe o resultado inteiro, incluindo as frequências criadas pela distorção. Essa diferença explica por que não basta dizer que dois pedais têm um controle de tonalidade: importa onde e como ele atua.

## O que fica ligado quando o efeito sai?

Pisar para desligar o drive não significa sempre tirar toda a eletrônica do caminho. Em **true bypass**, a ligação desvia do circuito de efeito, conforme o projeto. Num bypass com buffer, um circuito continua recebendo o sinal e entregando-o à saída.

O **buffer analógico** recebe o sinal exigindo pouco da fonte e usa sua alimentação para entregá-lo ao trecho seguinte. Pode fazer isso sem aumentar a tensão. Sua utilidade não é dar mais volume: é mudar as condições elétricas da ligação, como foi explicado no [artigo sobre cabos](../BTS-A03/article.md). [R2](#r2)

Assim, o mesmo cabo longo pode influenciar menos uma guitarra quando fica depois de um buffer apropriado. Se todos os pedais desligados apenas unirem seus cabos, o captador continua ligado ao conjunto desse cabeamento. A escolha entre os tipos de bypass depende desse percurso; não determina sozinha a qualidade do pedal ligado.

Também é preciso separar bypass de compatibilidade. Um pedal aceitar a guitarra não significa que sua entrada aceite qualquer saída de linha, muito menos a saída de potência de um amplificador.

## A bateria não fornece o sinal da guitarra

Desconectar a bateria pode fazer o drive parar, embora a guitarra continue produzindo sinal. A bateria fornece energia para o circuito trabalhar; a guitarra fornece a variação que será transformada. No desenho, a alimentação chega ao efeito por esse motivo: não é uma estação por onde a nota passa.

Na fonte, a tensão, a polaridade e o tipo de alimentação precisam corresponder ao que o pedal pede. A polaridade indica como os terminais positivo e negativo se ligam ao conector. Uma fonte que encaixa fisicamente ainda pode estar errada e danificar o aparelho. [R5](#r5)

A capacidade de corrente indica quanto a fonte pode fornecer. Ter capacidade maior que o consumo exigido não obriga o pedal a consumir tudo. Já uma fonte que não atende às condições de uso pode impedir o funcionamento correto.

Saídas isoladas podem ajudar quando certas ligações entre aparelhos introduzem ruído. Não são uma solução para qualquer zumbido. Se o problema apareceu ao acrescentar um pedal, a fonte e as novas conexões merecem ser examinadas junto com os ajustes do efeito.

## Para quem quer ir mais fundo

Abrir uma lista de componentes ainda não é ouvir o pedal. Um capacitor pode participar de um filtro; transistores ou amplificadores operacionais podem ajudar a aumentar o sinal; diodos podem participar de seu recorte. Mas o resultado nasce de como essas peças trabalham juntas, com determinados valores e alimentação. Dizer apenas “tem este diodo” é como identificar um ingrediente sem conhecer a receita: há informação ali, mas ela não descreve o prato inteiro. [R3](#r3) [R4](#r4)

O nome de uma tecnologia de delay analógico guarda uma comparação bastante concreta: **BBD**, de *bucket brigade device*, lembra uma fila de pessoas passando baldes de mão em mão. No circuito, estágios passam adiante pequenas quantidades de carga elétrica, guardando a informação de amplitude até a transferência seguinte. O ritmo dessas passagens é comandado por um relógio, ou *clock*, e a travessia cria atraso. A comparação ajuda a visualizar as etapas; o que circula no circuito é carga elétrica, não uma série de números digitais. [R1](#r1)

Logo, ter clock não é suficiente para classificar o áudio como digital. Nem ter presets: há delay com caminho BBD analógico e controle por CPU, um processador que comanda o funcionamento. O controle pode usar números sem que o sinal musical atravesse uma conversão analógico-digital. [R6](#r6)

## Próximos conteúdos

[Anterior: ganho e níveis](../BTS-A04/article.md) · [Próximo: ordem dos pedais](../BTS-A06/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Circuito descrito como exemplo funcional; nenhum esquema de montagem ou medição é proposto.

### R1

BOSS / Lee Glynn. [Comparing Analog and Digital Delay Pedals](https://articles.boss.info/comparing-analog-and-digital-delay-pedals/), discussão de BBD e processamento digital. Usado para distinguir tecnologia da linha de atraso.

### R2

Paul White / Roland. [The truth about true bypass and buffered guitar pedals](https://www.roland.com/uk/blog/the-truth-about-true-bypass-and-buffered-guitar-pedals/), seções sobre bypass e buffer. Compatibilidade de nível deve ser conferida separadamente.

### R3

Hank Zumbahlen / Analog Devices. [AN-649: Using the Analog Devices Active Filter Design Tool](https://www.analog.com/en/resources/app-notes/AN-649.html), tipos de filtros e respostas de frequência e fase.

### R4

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seções de distorção harmônica e intermodulação. A presença de novas componentes não define sozinha a preferência musical.

### R5

Truetone. [FAQ — Voltage, Polarity, and Current](https://www.truetone.com/FAQ/), compatibilidade de tensão, polaridade e consumo. As configurações de um produto não são regra para qualquer fonte.

### R6

BOSS. [DM-101 — Delay Machine](https://www.boss.info/global/products/dm-101/), arquitetura descrita como áudio BBD analógico com controle por CPU. Exemplo de separação entre controle e caminho de áudio, sem recomendação comercial.
