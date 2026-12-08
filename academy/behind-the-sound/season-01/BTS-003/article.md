# Como funciona uma interface de áudio?

> O que acontece entre os conectores da interface e os dados que chegam ao computador?

<!-- BTS-003; Behind the Sound; Temporada 1; versão 0.1; 2026-12-08;
estado Revisão editorial e técnica concluída; publicação direta autorizada. Ficha e histórico em publication.md. -->

A mesma interface recebe um microfone num conector XLR e uma guitarra num plugue de instrumento. Nos fones, você escuta os dois junto de uma base que vem do computador. A caixa parece pequena para tantos caminhos porque reúne funções que poderiam existir em equipamentos separados.

A interface não é apenas um adaptador de tomadas. Ela precisa receber sinais elétricos diferentes, convertê-los quando necessário e organizar o retorno para a escuta. [R1](#r1)

## Um conector pode dar acesso a entradas diferentes

Num conector combinado, o encaixe XLR e o encaixe de plugue podem levar a circuitos ou ajustes diferentes. O formato compartilhado economiza espaço; não transforma microfone, guitarra passiva e saída de teclado na mesma fonte.

O microfone pode entregar um sinal pequeno que precisa de bastante ganho. Uma guitarra passiva pede uma entrada que não altere demais a resposta do captador. Uma saída de linha já foi preparada para alimentar outro equipamento. É por isso que o painel pode oferecer seleções de microfone, linha e instrumento. A documentação de uma interface concreta mostra como essas escolhas mudam a entrada; não se deve presumir o mesmo funcionamento em todas. [R2](#r2)

Depois do circuito de entrada vem a conversão analógico-digital. O ADC entrega amostras: valores que representam o sinal. O equipamento organiza esses dados e os envia ao computador pelo transporte disponível, como USB. Dentro do mesmo conjunto também há controle, alimentação e uma referência de tempo para manter a conversão funcionando no ritmo necessário.

```mermaid
flowchart TD
    I["Entradas analógicas"] --> P["Seleção, adaptação e ganho"]
    P --> A["ADC"]
    A --> T["Controle e transporte digital"]
    T --> C["Computador"]
    C --> V["Recepção digital de saída"]
    V --> D["DAC"]
    D --> O["Saída de linha ou fones"]
    K["Clock e controle local"] -. "referência de tempo" .-> A
    K -. "referência de tempo" .-> D
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    class I,P,O analogico;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
    linkStyle 0,1,6 stroke:#FF5A00;
```

**Esquema conceitual:** ADC e DAC fazem as fronteiras entre as representações. As setas tracejadas são referências de tempo, não áudio. O desenho separa ida e volta para facilitar a leitura, embora o transporte possa usar a mesma conexão. Rotas locais de monitoração, fonte e detalhes internos foram omitidos.

## A saída também tem eletrônica

Na volta, o DAC produz um sinal analógico a partir das amostras recebidas. Uma saída de linha precisa alimentar adequadamente a entrada de monitores ativos ou de outro equipamento. Já os fones precisam de um estágio capaz de fornecer a energia exigida por sua carga.

Essas saídas podem ter controles diferentes. Baixar o volume dos fones normalmente muda sua escuta, não o sinal que o ADC já enviou à gravação. Se a entrada está distorcendo, reduzir a saída não desfaz o recorte anterior. É o mesmo raciocínio de [BTS-A04](../../season-00/BTS-A04/article.md), agora aplicado às funções da interface.

Uma saída de linha comum também não substitui a potência necessária a uma caixa passiva. A palavra “saída” não informa sozinha se ela foi feita para entregar dados, sinal de linha ou energia a um alto-falante.

## O que o programa de controle está controlando?

Algumas interfaces têm um mixer local. Ele combina entradas e reprodução do computador para formar uma ou mais misturas de escuta. O cantor pode receber mais voz nos fones sem que isso obrigue a mudar a mistura gravada ou a saída dos monitores. É preciso identificar o destino de cada controle.

Um programa no computador pode comandar esse mixer sem executar ali a mistura de áudio. Mover um controle por software não prova que o sinal fez uma ida e volta pela DAW. A documentação de monitoração direta mostra a possibilidade de ouvir a entrada localmente enquanto ela continua disponível para gravação. [R3](#r3)

Também existe **firmware**, o software que roda dentro do equipamento para controlar suas funções. Ele tem outro lugar na arquitetura que o driver instalado no computador. Um cuida de operações locais; o outro participa da comunicação com o sistema, conforme vimos em [BTS-002](../BTS-002/article.md).

A interface pode ainda oferecer entradas digitais. Nelas, o áudio já chega como dados; não precisa passar novamente pelo ADC só para entrar no computador. Essa expansão exige formatos e sincronização compatíveis, assunto de [BTS-009](../BTS-009/article.md).

## Para quem quer ir mais fundo

Os blocos do desenho não correspondem necessariamente a chips separados. Um **codec de áudio** pode reunir ADC e DAC; outros projetos distribuem conversão e controle entre vários componentes. Uma conexão de dados interna também não deve ser confundida com o conector externo do computador. [R4](#r4)

Quantidade de canais precisa vir acompanhada da condição de uso. Entradas analógicas, retornos de software e entradas digitais são contagens de funções diferentes. Certas combinações de taxa e transporte podem limitar os canais disponíveis. Um número na embalagem não descreve todas as rotas simultâneas.

Por fim, o fato de a interface ter entrada e saída não prova que sua monitoração direta seja analógica. Pode haver conversão e mistura digital dentro dela. A escolha entre esse percurso e o software é apresentada no [mapa da gravação](../BTS-001/article.md#figura-1--mapa-mestre-digital). O manual do equipamento é que permite localizar os caminhos no caso real.

## Próximos conteúdos

[Anterior: o que é um driver de áudio?](../BTS-002/article.md) · [Próximo: como funciona um pré-amplificador?](../BTS-004/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Focusrite. [What is an audio interface?](https://support.focusrite.com/hc/en-gb/articles/21116255488402-What-is-an-audio-interface). Funções de entrada e saída. Não adotadas generalizações comerciais sobre qualidade de interfaces internas ou externas.

### R2

Focusrite. [Scarlett 2i2 4th Gen hardware features](https://userguides.focusrite.com/hc/en-gb/articles/19640363197458-Scarlett-2i2-4th-Gen-hardware-features). Exemplo documentado de entradas, controles e saídas. Arquitetura específica não é regra para todo conector combinado.

### R3

Focusrite. [What is direct monitoring?](https://support.focusrite.com/hc/en-gb/articles/207546305-What-is-direct-monitoring). Separação entre envio para a DAW e escuta local. Não implica monitoração fisicamente instantânea.

### R4

Analog Devices. [Basics of Embedded Audio Processing, capítulo 5](https://www.analog.com/media/en/dsp-documentation/embedded-media-processing/embedded-media-processing-chapter5.pdf). Arquitetura de sistemas de áudio, conversão e interfaces entre componentes. Sem reprodução de especificações de produtos antigos.
