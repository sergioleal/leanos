# O caminho do som: do instrumento ao alto-falante

> O que acontece entre tocar uma nota e ouvir o amplificador?

<!-- BTS-A01; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

A guitarra está ligada, o amplificador está no volume certo e basta encostar a palheta na corda para o som preencher a sala. Entre esse gesto e o que você ouve, a informação muda de forma mais de uma vez. Primeiro há uma corda vibrando. Depois, um sinal elétrico. No alto-falante, esse sinal volta a produzir movimento e som.

É esse caminho que une instrumento, pedais, amplificador e caixa. O nome **rig** costuma designar esse conjunto. Conhecer suas etapas ajuda a entender por que trocar uma delas pode mudar tanto o resultado.

## Da corda à caixa

Na guitarra com captadores magnéticos, o movimento das cordas produz uma variação elétrica por meio da interação com ímãs e bobinas. O captador não precisa ouvir a guitarra pelo ar: ele responde ao movimento da corda no campo magnético. [R1](#r1)

O cabo leva o sinal aos próximos equipamentos. Um pedal pode alterar seu equilíbrio de graves e agudos, acrescentar distorção ou produzir um efeito. Sem pedal, o sinal pode seguir direto para a entrada do amplificador. [R4](#r4)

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

Dentro do amplificador, o **pré-amplificador**, ou pré, recebe o sinal e o prepara para as etapas seguintes. Em um amplificador de guitarra, ele também costuma participar do timbre: controles de tonalidade, ganho e saturação podem estar nessa seção. [R2](#r2)

Já o **estágio de potência** fornece energia elétrica para acionar o alto-falante. Essa energia vem da alimentação do amplificador, sob controle do sinal que entrou. A pequena energia captada das cordas não movimentaria sozinha todo o sistema de reprodução. [R8](#r8)

O alto-falante transforma energia elétrica em movimento e som. A caixa, também chamada de gabinete, influencia como ele trabalha e espalha esse som. Por isso uma caixa de guitarra participa do timbre: trocar o alto-falante ou o gabinete pode mudar o resultado mesmo com o amplificador nos mesmos ajustes. [R2](#r2) [R5](#r5)

Quando pré, potência e alto-falante estão reunidos, temos um **combo**. Quando a amplificação fica em um **cabeçote**, a caixa é externa. A divisão em funções continua útil nos dois casos. [R2](#r2)

## O efeito antes ou depois do pré

Você pode ligar um delay na entrada do amplificador e ouvir suas repetições passarem pelo mesmo pré que dá drive à guitarra. Se o amplificador tiver um loop entre pré e potência, há outra possibilidade: colocar o delay depois dessa primeira transformação. [R4](#r4)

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

Uma ligação elétrica retirada antes do alto-falante segue outro caminho. Ela pode ser muito útil, mas não inclui automaticamente o som da caixa no ar e a captação do microfone.

Com o baixo, é comum encontrar uma **DI**, ou direct box, entre instrumento e mesa. Ela adapta o sinal elétrico para uma conexão apropriada, tipicamente à entrada de microfone. A voz começa no ar e precisa de um microfone; um teclado com saída de áudio pode alimentar uma entrada de linha compatível. O ponto de partida muda, e com ele mudam as etapas necessárias. [R6](#r6)

A potência de reprodução continua existindo no PA: pode estar em um amplificador separado ou dentro de uma caixa amplificada. [R8](#r8)

## Para quem quer ir mais fundo

O mesmo conector pode aparecer em ligações muito diferentes. A saída de potência destinada ao alto-falante não deve ser conectada diretamente a uma entrada comum de instrumento, microfone ou linha. Existem dispositivos específicos para captar essa saída; alguns ainda exigem que o amplificador permaneça ligado a uma caixa ou carga adequada. É uma condição do projeto, não algo que o formato do plugue resolve. [R7](#r7)

Na parte elétrica do caminho, o que se transporta é um sinal de áudio, não uma onda sonora dentro do cabo. No ar, o som é uma perturbação mecânica. Separar esses dois momentos permite reconhecer o que foi incluído em uma gravação e por que uma saída direta pode soar diferente do microfone diante do combo. [R2](#r2) [R3](#r3)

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
