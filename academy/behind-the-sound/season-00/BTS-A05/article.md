# O que acontece dentro de um pedal analógico?

> Como um pequeno circuito pode filtrar, amplificar ou distorcer o sinal do instrumento?

<!-- BTS-A05; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

O pedal parece uma caixa com entrada, saída e alguns controles. Por dentro, essas peças participam de um circuito que recebe o sinal da guitarra e altera alguma de suas características. Aqui aprofundamos o bloco de efeitos do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico), usando [impedância](../BTS-A03/article.md) e [ganho](../BTS-A04/article.md).

## Primeiro, acompanhe os trabalhos do pedal

Imagine uma bancada de trabalho: uma ferramenta pode retirar parte do material, outra mudar sua forma e uma terceira preparar a entrega. Em um pedal, filtros mudam o equilíbrio de frequências, o estágio de efeito transforma o sinal e a saída o encaminha ao próximo equipamento.

A bancada representa uma sequência de funções, não peças que esperam uma nota inteira chegar. Um circuito pode reunir esses trabalhos ou executá-los em outra ordem. A alimentação fornece energia às ferramentas ativas; não é uma camada de som que se mistura obrigatoriamente à música.

Assim, mudar o controle de drive e mudar o controle de saída podem dar resultados distintos mesmo com volume final parecido. Para entender o pedal, interessa saber **qual trabalho o botão altera**. Os nomes dos componentes virão depois dessa pergunta.

```mermaid
flowchart TD
    E["Entrada"] --> C["Acoplamento e adaptação"]
    C --> F["Filtros e estágio de efeito"]
    F --> N["Controle de nível e saída"]
    A["Alimentação"] -. "energia para os estágios ativos" .-> F
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1,2 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** a arquitetura varia. Não é necessário que todo pedal tenha todos esses blocos, nem que eles apareçam nessa ordem. Alimentação é um caminho de energia, distinto da cadeia de áudio.

## O que é e por que importa

Em um caminho de áudio analógico, a informação é representada por grandezas elétricas, sem precisar virar uma sequência de números para o efeito acontecer. Resistores, capacitores, transistores, amplificadores operacionais e diodos podem participar do processamento. O componente isolado não explica o timbre: importam as conexões, valores, condições de alimentação e interação com a fonte e a carga.

## Como funciona

### Adaptar a entrada e a saída

Um **buffer analógico** permite que um estágio receba o sinal com pouco carregamento da fonte e forneça uma saída capaz de alimentar a etapa seguinte. Pode ter ganho de tensão próximo de um: mudar a impedância não exige aumentar a amplitude. [R2](#r2)

O buffer discutido aqui é um circuito elétrico. Ele não é o bloco de amostras que estudaremos no áudio digital. Também não garante compatibilidade com qualquer nível de linha ou saída de potência.

### Filtrar

Filtros alteram a relação entre componentes de diferentes frequências. Um passa-altas pode reduzir graves; um passa-baixas pode reduzir agudos. Redes de filtragem aparecem em controles de tonalidade, no condicionamento antes de um estágio de ganho e no tratamento depois dele. Seus efeitos de fase e tempo também fazem parte da resposta. [R3](#r3)

Considere um filtro que remove parte dos graves **antes** da saturação. Ele modifica o sinal que chega ao estágio não linear. Colocar um filtro parecido depois não garante o mesmo resultado, porque a saturação já gerou novas componentes. Retomaremos essa diferença em BTS-A06.

### Amplificar e saturar

Na região aproximadamente linear, um estágio multiplica a tensão pela relação de ganho. Quando a relação deixa de ser proporcional, a forma muda. Diodos, transistores e os limites de um amplificador podem produzir comportamentos diferentes de recorte. A quantidade e a distribuição de componentes geradas dependem do circuito e do sinal, não apenas do nome do componente. [R4](#r4)

Um controle de saída pode reduzir a amplitude desse resultado antes de enviá-lo ao amplificador. Como vimos em A04, reduzir o nível depois não remove a distorção já produzida.

### Alimentar

Os estágios ativos precisam de energia. Antes de conectar uma fonte, verifique tensão, corrente disponível, polaridade, tipo de alimentação e o que o manual do pedal admite. Uma fonte com capacidade maior de corrente não obriga o pedal a consumir todo esse valor; tensão ou polaridade incorretas podem danificá-lo. Saídas isoladas podem ajudar em certas interconexões, mas não são uma solução universal para ruído. [R5](#r5)

## Exemplo prático: dois controles com resultados diferentes

Imagine um circuito ilustrativo com filtro, ganho variável, limitador e atenuador de saída. Aumentar o ganho faz mais trechos da forma de onda atingirem o limitador; aumentar apenas o nível final amplia o sinal já processado, até que alguma etapa posterior também encontre seu limite.

Por isso, dois ajustes que produzem volumes finais semelhantes podem ter timbres e respostas diferentes. A comparação faz sentido quando se informa onde cada controle atua, não apenas a posição dos botões.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### Áudio analógico e controle

“Analógico” também não significa “sempre sem clock”. Um delay BBD pode transportar valores analógicos de carga em etapas comandadas por um relógio. Analógico e contínuo no tempo não são categorias equivalentes em toda arquitetura. [R1](#r1)

BBD é a sigla de uma linha de atraso que transfere valores analógicos entre estágios. O relógio coordena essas transferências; não transforma por si só cada valor em um número.

## Mitos e equívocos comuns

**“True bypass descreve o circuito do efeito.”** Descreve a conexão no estado de bypass. O processamento quando ligado é outra questão. Um bypass com buffer mantém um estágio eletrônico no caminho; nenhum dos nomes garante superioridade em todo rig. [R2](#r2)

**“Pedal com controle digital tem obrigatoriamente áudio digital.”** Controles e caminho de áudio podem usar tecnologias diferentes. Há equipamento documentado com áudio BBD analógico e controle por CPU. [R6](#r6)

## O que aprendemos

Um pedal combina funções elétricas. Para explicá-lo, siga o sinal e pergunte onde há adaptação, filtro, ganho, não linearidade e controle de saída. Isso constrói uma compreensão reutilizável em vez de atribuir o resultado a uma peça supostamente mágica.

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
