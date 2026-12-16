# O caminho do som: do instrumento ao alto-falante

> O que acontece entre tocar uma nota e ouvir o amplificador?

<!-- BTS-A01; Behind the Sound; Temporada 0; versão 0.7; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Toque a guitarra desligada do amplificador. Você ouve as cordas, mas o som é discreto. Ligue o equipamento e a mesma palhetada pode preencher a sala. O que aconteceu entre a corda e aquele alto-falante?

A corda não passou a vibrar com a força necessária para encher a sala. O captador transformou seu movimento numa variação elétrica, e o amplificador usou essa variação para controlar a energia que recebe da tomada ou de outra alimentação. Na outra ponta, o alto-falante moveu o ar. A palhetada deu o comando; a energia para aquele som forte veio da alimentação do amplificador.

Instrumento, pedais, amplificador e caixa formam o conjunto que muitos músicos chamam de **rig**. Mesmo quando parecem um único sistema, cada parte faz algo com o sinal.

## Da corda à caixa

Perto das cordas estão os captadores. Dentro de um captador magnético há ímãs e uma bobina, feita de fio enrolado. O movimento da corda nesse campo magnético produz uma variação elétrica na bobina. É o início do sinal que vai sair da guitarra. O captador não precisa captar pelo ar o som que você ouve ao tocar desligado. [R1](#r1)

O cabo leva esse sinal à entrada do amplificador, diretamente ou passando por pedais. Se houver um drive no caminho, ele pode modificar a forma do sinal e produzir distorção. Um equalizador muda a proporção entre graves, médios e agudos. Um delay acrescenta repetições. Os efeitos recebem o que saiu da guitarra e entregam uma versão modificada à próxima etapa. [R4](#r4)

### Figura 1 — Mapa mestre analógico

```mermaid
flowchart TD
    I["Instrumento e captador"] --> P["Pedais analógicos opcionais"]
    P --> A["Pré-amplificador"]
    A --> F["Amplificador de potência"]
    F --> C["Alto-falante e caixa"]
    C -. "propagação acústica" .-> S["Som no ambiente"]
    classDef eletrico fill:#141416,stroke:#FF5A00,color:#F6F6F2,stroke-width:2px;
    classDef acustico fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    class I,P,A,F eletrico;
    class C,S acustico;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
    linkStyle 4 stroke:#B8B8B4;
```

**Legenda:** as setas contínuas mostram sinal elétrico analógico; a tracejada, som se propagando no ar. Os blocos indicam funções e podem estar reunidos no mesmo equipamento. Pedais são opcionais. O desenho é conceitual, sem valores medidos.

Dentro do amplificador há duas funções que vale distinguir. O **pré-amplificador**, ou pré, recebe o sinal do instrumento. Ele pode aumentá-lo e mudar seu timbre por meio dos controles de graves, médios e agudos. Num canal de drive, pode também produzir distorção. Por isso, mudar o ajuste do pré pode transformar a guitarra antes mesmo de o sinal chegar à potência. [R2](#r2)

O **estágio de potência** assume o trabalho de mover o alto-falante. Pense no esforço que ele faz numa nota grave forte: o conjunto móvel precisa ir e voltar acompanhando a execução. A pequena saída da guitarra não foi feita para entregar essa energia. Ela informa como o movimento deve variar; a potência fornece o necessário para produzi-lo. É por isso que uma saída que serve para levar sinal a outro aparelho pode não servir para ligar uma caixa passiva. [R8](#r8)

No alto-falante, a corrente elétrica faz um conjunto móvel vibrar. Esse movimento põe o ar em vibração: você volta a ter som no ambiente. O alto-falante e a caixa que o abriga, também chamada de gabinete, não reproduzem todas as frequências da mesma maneira. Sua resposta ajuda a dar o caráter conhecido de uma caixa de guitarra. Trocar esse conjunto pode mudar bastante o timbre sem mexer no pré. [R2](#r2) [R5](#r5)

Você encontra essas funções reunidas num **combo**, pronto para receber o instrumento e produzir som. Num **cabeçote**, a amplificação fica separada da caixa. Muda a organização do equipamento, mas continua sendo preciso receber o sinal, fornecer potência e mover o ar. [R2](#r2)

## O efeito antes ou depois do pré

Com um delay antes da entrada do amplificador, o pré recebe a nota tocada e suas repetições. Se ele estiver distorcendo, tudo isso entra na distorção. Mas alguns amplificadores permitem inserir o efeito entre pré e potência. Nesse caso, o delay recebe o som já transformado pelo pré e cria repetições a partir dele. A posição mudou o que o efeito recebeu. [R4](#r4)

### Figura 2 — Exemplo de loop em série

```mermaid
flowchart TD
    A["Pré-amplificador"] --> S["Send: saída do loop"]
    S --> E["Efeito externo compatível"]
    E --> R["Return: retorno do loop"]
    R --> F["Amplificador de potência"]
    classDef eletrico fill:#141416,stroke:#FF5A00,color:#F6F6F2,stroke-width:2px;
    class A,S,E,R,F eletrico;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Legenda:** este recorte mostra um loop em série conectado. O sinal sai pelo send, passa pelo efeito e volta pelo return antes da potência. A posição, os níveis e a operação do loop dependem do amplificador.

Nem todo amplificador tem esse recurso. O manual informa onde ele atua e quais equipamentos aceita. Esse loop também não é o pedal que grava uma frase e a repete: são usos diferentes da palavra.

## Quando o som precisa chegar ao público

No ensaio, o combo pode ser suficiente para você se ouvir. No palco, uma opção é colocar um microfone diante da caixa e mandar o sinal à mesa. O microfone capta o som que o alto-falante já produziu e o transforma novamente em sinal elétrico. Dispositivos que fazem esse tipo de conversão de energia são chamados de **transdutores**. [R3](#r3)

### Figura 3 — Captura por microfone

```mermaid
flowchart TD
    S["Som do combo no ar"] -. "captação acústica" .-> M["Microfone"]
    M --> X["Entrada de microfone da mesa"]
    X --> G["Saída para sistema de gravação"]
    X --> P["Saída para sistema de PA"]
    classDef eletrico fill:#141416,stroke:#FF5A00,color:#F6F6F2,stroke-width:2px;
    classDef acustico fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    class M,X,G,P eletrico;
    class S acustico;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
    linkStyle 0 stroke:#B8B8B4;
```

**Legenda:** a mesa pode encaminhar o sinal à gravação e ao PA, o sistema de sonorização do público, conforme suas saídas e seu roteamento. O desenho omite as etapas internas desses destinos. [R8](#r8)

Se você retirar o sinal antes do alto-falante, a gravação pula uma parte importante desse encontro. É como ouvir a mesma execução por outro ponto do caminho: o gabinete ainda não marcou o timbre e o microfone ainda não escolheu o que captar diante dele. Essa saída pode ser útil, mas não carrega automaticamente o som completo que você está ouvindo na sala.

No baixo, você pode encontrar uma **DI**, também chamada de direct box, entre o instrumento e a mesa. Ela recebe o sinal elétrico e o adapta para uma entrada apropriada, frequentemente a de microfone. Apesar do nome dessa entrada, a DI não está ouvindo o baixo no ar. Está recebendo a saída do instrumento. [R6](#r6)

Uma voz começa de outra forma: já existe como som no ar, então precisa de microfone. Um teclado com saída de áudio já fornece um sinal elétrico e pode alimentar uma entrada de linha compatível. Não é preciso encaixar todo instrumento no caminho da guitarra: a pergunta é de onde o sinal vem e o que ainda precisa acontecer para ouvi-lo.

A potência de reprodução continua existindo no PA: pode estar em um amplificador separado ou dentro de uma caixa amplificada. [R8](#r8)

## Para quem quer ir mais fundo

O mesmo conector pode aparecer em ligações muito diferentes. A saída de potência destinada ao alto-falante não deve ser conectada diretamente a uma entrada comum de instrumento, microfone ou linha. Existem dispositivos específicos para captar essa saída; alguns ainda exigem que o amplificador permaneça ligado a uma caixa ou carga adequada. É uma condição do projeto, não algo que o formato do plugue resolve. [R7](#r7)

Ao seguir o caminho, pergunte o que existe naquele ponto: eletricidade variando num circuito ou ar em movimento? A saída da guitarra pertence ao primeiro caso; o espaço entre caixa e microfone, ao segundo. Essa pequena pergunta ajuda a descobrir o que uma gravação incluiu — e que parte do timbre ficou para trás. [R2](#r2) [R3](#r3)

## Próximos conteúdos

- [BTS-A02 — O que é o som e como ele vira um sinal elétrico?](../BTS-A02/article.md): vibração, captadores e microfones.
- [BTS-A03 — O que realmente viaja pelo cabo do instrumento?](../BTS-A03/article.md): tensão, corrente, impedância e capacitância.

Consulte o [percurso da Temporada 0](../README.md) e o [catálogo completo](../../../CATALOG.md).

## Referências

As fontes abaixo foram consultadas em **2026-12-08**. O artigo usa explicações documentais e diagramas conceituais próprios; não apresenta experimentos ou medições. As fontes de fabricantes fundamentam os conceitos indicados, sem recomendação comercial. Não foi atribuída edição ou data de publicação quando não confirmada.

### R1

Robbie Calvo / Yamaha. *A Guide to Electric Guitar Pickups*. 2023-09-13. [Documento](https://hub.yamaha.com/guitars/g-electric/a-guide-to-electric-guitar-pickups/), seção “What Is a Pickup?”. Fundamenta a função do captador magnético.

### R2

Roland. *Inside a Guitar Amplifier – Part. 1*. [Documento](https://www.roland.com/uk/blog/inside-guitar-amplifier-part-1/), seções “Anatomy of a Basic Guitar Amplifier”, “The Preamp”, “Power Amp” e “The Speaker and the Speaker Cabinet”. Fundamenta a divisão funcional e os formatos combo/cabeçote. O texto adota um mapa simplificado, sem generalizar todos os circuitos descritos pela fonte a qualquer amplificador.

### R3

Shure. *Mic Basics: Transducers, Polar Patterns, & Frequency Response*. [Documento](https://www.shure.com/en-US/insights/microphone-basics-transducers-polar-patterns-frequency-response), seção “Understanding Microphone Transducers”. Fundamenta a conversão acústica em elétrica no microfone.

### R4

Lee Glynn / BOSS. *Getting the Most Out of Your Overdrive Pedal*. [Documento](https://articles.boss.info/getting-the-most-out-of-your-overdrive-pedal/), seções “How Overdrive Pedals Work” e “In the FX Loop”. Fundamenta o exemplo de overdrive e sua posição entre pré e potência.

### R5

Celestion. *Open Back or Closed Back Cabinet – Which is for Me?* [Documento](https://celestion.com/blog/open-back-or-closed-back-cabinet-which-is-for-me/), introdução e seções sobre gabinetes abertos e fechados. Fundamenta a participação do gabinete na resposta e irradiação, sem tratar descrições subjetivas como medições.

### R6

Radial Engineering. *What is a DI?* [Documento](https://www.radialeng.com/what-is-a-direct-box), introdução e seções “‘Balanced’ / ‘Unbalanced’” e “Active or Passive”. Fundamenta adaptação para conexão à mesa e a necessidade de compatibilidade com a fonte.

### R7

Radial Engineering. *JDX 48 FAQ*. [Documento](https://www.radialeng.com/product/jdx-48/faq), perguntas “Can I use the JDX 48 without a speaker cabinet or load box connected?” e “Can I use the Radial JDX 48 like a regular DI box?”. Exemplo documentado de dispositivo específico para saída de amplificador que não substitui uma carga; não generaliza suas especificações para toda DI.

### R8

Brett Armstrong / Yamaha. *Understanding Basic Audio*. [Guia em PDF](https://www.yamaha.com/US/houseofworship/downloadables/Audio-System-How-to-Guides/understanding-basic-audio-updated.pdf), páginas impressas 2–5 e 11: “Signal Flow”, “Mixing Console”, “Power Amplifiers”, “Main Speakers” e glossário. Fundamenta a função da mesa e a distinção entre potência externa e caixas amplificadas.
