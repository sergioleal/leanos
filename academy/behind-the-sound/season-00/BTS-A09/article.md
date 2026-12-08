# Microfones, DI e conexões balanceadas

> Como levar voz, instrumento ou amplificador à mesa sem confundir captura com adaptação elétrica?

<!-- BTS-A09; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

A mesa recebe um microfone diante da caixa de guitarra, uma DI ligada ao baixo e a saída de linha de um teclado. Os três caminhos transportam áudio, mas começam em pontos diferentes e não capturam necessariamente o mesmo conjunto de transformações.

Retomamos a [captura do mapa mestre](../BTS-A01/article.md#figura-3--captura-por-microfone), agora com a base de [sinal](../BTS-A02/article.md), [impedância](../BTS-A03/article.md) e [níveis](../BTS-A04/article.md).

## Antes dos conectores, escolha o que será capturado

Há uma diferença entre ouvir a voz de alguém no ambiente e receber um sinal elétrico que já saiu de outro equipamento. O microfone realiza a primeira tarefa; uma DI adapta a segunda. Eles não registram obrigatoriamente as mesmas etapas.

O modelo mental é seguir o ponto de retirada: microfone diante da guitarra amplificada inclui o som da caixa e a captação; DI no instrumento pode retirar o sinal antes disso. Na mesa, ambos podem chegar por conectores parecidos, mas percorrem histórias diferentes.

Isso ajuda a entender por que uma gravação direta pode não soar como você ouve o amplificador no quarto. Antes de julgar o resultado, identifique quais funções entraram na captura. Mais adiante veremos como uma conexão balanceada ajuda a tratar perturbações durante o transporte.

```mermaid
flowchart TD
    C["Som da voz ou caixa"] -. "captação acústica" .-> M["Microfone"]
    M --> P["Entrada de microfone da mesa"]
    I["Saída de instrumento compatível"] --> D["DI"]
    D --> P
    T["Saída de linha de teclado"] --> L["Entrada de linha compatível"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 1,2,3,4 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** os caminhos são alternativas de entrada, não instruções de ligação aplicáveis a qualquer aparelho. Uma DI de instrumento não deve ser presumida compatível com uma saída de potência.

## O que é e por que importa

Um **microfone** converte uma condição acústica em sinal elétrico. Uma **DI** recebe um sinal elétrico e o adapta para uma conexão adequada, frequentemente balanceada e destinada à entrada de microfone da mesa. Uma DI comum não registra por si só o som do gabinete no ar. [R1](#r1) [R2](#r2)

Assim, “gravar direto” precisa ser explicado: de qual saída, antes ou depois de quais etapas? O ponto de retirada é parte do significado do conteúdo gravado.

## Como funciona

### Captura por microfone

O princípio do transdutor, a resposta em frequência e a direcionalidade descrevem aspectos distintos. Um dinâmico e um condensador não são simplesmente versões de baixa e alta qualidade da mesma coisa. A sensibilidade indica a saída em relação a uma excitação acústica definida; não significa que o microfone escolhe ouvir somente uma fonte distante.

O padrão polar descreve a resposta por direção, sob condições e frequências específicas. Um cardioide tem rejeição em certas direções, mas não uma região completamente imune a som. Posição e distância alteram a relação entre som direto, reflexões e outras fontes. [R1](#r1)

### Captura por DI

DIs passivas podem usar transformador; DIs ativas usam eletrônica alimentada. A entrada precisa ser apropriada à fonte. Saída alta, captador passivo e piezoelétrico impõem condições diferentes; “ativa” ou “passiva” não determina superioridade universal.

Uma saída **thru** pode encaminhar o instrumento ao amplificador enquanto outra saída segue para a mesa. Em muitos projetos ela é uma conexão paralela; em outros há buffer. Isso muda a carga vista pelo instrumento e deve ser verificado na documentação. [R2](#r2)

### O que torna a conexão balanceada

Uma interligação balanceada depende da simetria das impedâncias dos dois condutores de sinal em relação à referência e de uma recepção diferencial adequada. O receptor procura a diferença entre as entradas; perturbações semelhantes nas duas podem ser rejeitadas. Essa capacidade é finita e depende também da implementação. [R3](#r3)

Ter duas tensões perfeitamente opostas é uma implementação possível, não a definição completa de balanceamento. Uma saída com balanceamento de impedância pode não excitar ambos os condutores com áudio. E um conector XLR ou TRS não garante sozinho que o circuito esteja balanceado.

## Exemplo prático: alimentar e conectar corretamente

Muitos microfones condensadores e algumas DIs ativas utilizam **phantom power**. Em uma conexão convencional apropriada, a alimentação chega pelos condutores de áudio em relação à referência. O valor e a compatibilidade precisam ser conferidos. Phantom não é a mesma coisa que alimentação de pedal ou bias de microfone de lapela. [R5](#r5)

Antes de conectar uma fonte elétrica à mesa, identifique sua saída e a entrada correta. Para microfonar a caixa, o trajeto inclui alto-falante, gabinete e ar; para usar uma DI no baixo, esses elementos podem ficar fora da captura. A mesa poderá receber os dois percursos, mas combiná-los exige atenção à polaridade, ao atraso relativo e ao resultado da soma.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### A engenharia por trás: diferença e modo comum

Em um exemplo ideal, uma entrada recebe `s + n` e a outra recebe `−s + n`, em que `s` é o sinal e `n` uma perturbação idêntica. A diferença é `2s`: a parcela comum desaparece. Se a perturbação chegar de forma desigual ou o receptor não for ideal, sobrará resíduo.

O modelo explica o princípio; não prevê quantos decibels um cabo real rejeitará. A especificação de **CMRR**, rejeição de modo comum, precisa de frequência, condições de impedância e método. [R4](#r4)

## Mitos e equívocos comuns

**“XLR é sempre microfone e TRS é sempre estéreo.”** Conectores podem cumprir funções diferentes. Um TRS pode transportar um canal mono balanceado ou outra ligação; é o circuito que define o uso.

**“Balanceado elimina todo ruído.”** Rejeição não é infinita. Ruído diferencial, falhas de blindagem e problemas internos continuam possíveis. Alterar conexões de proteção elétrica não é uma solução aceitável. [R3](#r3)

## O que aprendemos

Microfone transforma som em eletricidade; DI adapta uma fonte elétrica. Balanceamento diz respeito à interligação e à rejeição de modo comum. Para interpretar a captura, identifique primeiro a origem e o ponto em que o sinal entrou no sistema.

## Próximos conteúdos

[Anterior: caixa e alto-falante](../BTS-A08/article.md) · [Próximo: ruído e microfonia](../BTS-A10/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo diferencial ideal, sem medições de rejeição ou comparação de microfones.

### R1

Shure. [Microphone Techniques for Live Sound Reinforcement](https://www.shure.com/damfiles/default/global/documents/publications/en/performance-production/microphone_techniques_for_live_sound_reinforcement_english.pdf-3df433145fca686a736beeb5da588efa.pdf), seções “Microphone Characteristics” e “Microphone Placement”. Princípios, resposta, direcionalidade e posicionamento.

### R2

Radial Engineering. [What is a DI?](https://www.radialeng.com/what-is-a-direct-box) e [Tech Corner D.I. FAQs](https://www.radialeng.com/what-di-faq), discussão de fontes e thru. As respostas de modelos específicos não são regras para toda DI.

### R3

Institute of Professional Sound. [Impedance](https://ips.org.uk/encyclopedia/impedance/), simetria das impedâncias em linha balanceada. Rane Technical Staff. [Sound System Interconnection](https://www.ranecommercial.com/legacy/note110.html), RaneNote 110, revisão de novembro de 2015. Interligação balanceada, blindagem e referências elétricas; não se propõem modificações de aterramento ao leitor.

### R4

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seção “CMR or CMRR”. Rejeição de modo comum e condições de especificação.

### R5

Shure. [Phantom Power vs Bias Voltage](https://www.shure.com/en-US/insights/shure-tech-tip-phantom-power-vs-bias-voltage), 2007-02-05. Alimentações e seus circuitos distintos.
