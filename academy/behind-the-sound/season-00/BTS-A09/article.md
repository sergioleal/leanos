# Microfones, DI e conexões balanceadas

> Como levar voz, instrumento ou amplificador à mesa sem confundir captura com adaptação elétrica?

<!-- BTS-A09; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Na passagem de som, o técnico coloca um microfone diante da caixa de guitarra e liga o baixo a uma DI. Os dois sinais podem chegar à mesa por conectores XLR. Mas o que aconteceu antes desses conectores é bem diferente: o microfone ouviu um alto-falante no ambiente; a DI recebeu diretamente um sinal elétrico.

## O microfone registra o que chegou até ele

Diante da caixa, o microfone capta um som que já passou pelo amplificador, pelo alto-falante e pelo gabinete. O ar e a posição de captação também entram no resultado. Aproximar o microfone, afastá-lo ou movê-lo em frente ao alto-falante pode alterar bastante a gravação sem mudar a regulagem da guitarra. [R1](#r1)

Isso também vale para voz. O microfone recebe o som que chega ao seu diafragma, a membrana que responde às variações de pressão. Junto da voz, podem chegar bateria, reflexões da sala e caixas de retorno. Apontar o microfone ajuda a mudar a proporção entre essas fontes; não permite selecionar perfeitamente uma delas e apagar todas as outras.

Um microfone **cardioide**, por exemplo, favorece algumas direções e reduz outras. Pense na posição como uma escolha sobre o que fica mais presente na mistura, não como um recorte que apaga o resto da sala. A região traseira costuma receber menos, mas não é surda; a resposta também muda com a frequência. [R1](#r1)

## A DI recebe eletricidade

A **DI**, ou caixa de injeção direta, faz outra tarefa. Ela recebe uma saída elétrica e a adapta para uma ligação apropriada, frequentemente balanceada e destinada à entrada de microfone da mesa. Uma DI comum no baixo não ouve o som da caixa: aquela parte acústica ficou fora da captura. [R2](#r2)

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

**Esquema conceitual:** microfone, DI e saída de linha são caminhos possíveis, conforme a fonte e a entrada. Uma DI comum de instrumento não deve receber a saída de potência de um amplificador; isso exige um dispositivo projetado para essa aplicação.

A entrada da DI precisa combinar com a fonte. Um captador passivo pode mudar de resposta se a entrada exigir corrente demais dele, como vimos em [BTS-A03](../BTS-A03/article.md). Uma saída ativa ou de linha oferece outras condições. Por isso, a escolha depende das características da fonte, do nível aceito e da impedância de entrada, não apenas da palavra “DI”. [R2](#r2)

A saída **thru** permite continuar até o amplificador enquanto outro caminho segue à mesa. Em muitos aparelhos, essa saída é uma ligação em paralelo com a entrada: o instrumento continua conectado também ao que vem depois. Em outros, há um buffer separando os trechos. O manual informa qual caso você tem e, portanto, como essa ligação pode afetar o instrumento.

Também é possível captar o baixo pela DI e microfonar a caixa ao mesmo tempo. Você ganha duas versões, não duas cópias idênticas. Uma passou pelo alto-falante e pelo ar; a outra não. Ao somá-las, diferenças de tempo e de polaridade podem reforçar ou enfraquecer frequências. Vale ouvir a mistura, além de aprovar cada canal separadamente.

## Por que uma ligação balanceada pode ser mais silenciosa?

Num palco, o cabo divide espaço com alimentação, luzes e outros equipamentos. Uma ligação balanceada tenta aproveitar uma coisa: se uma perturbação aparecer igual nos dois condutores, comparar a diferença entre eles pode deixar essa parte comum de fora. Pense em dois valores que sobem pela mesma quantidade: a diferença entre eles continua igual. A entrada usa uma comparação elétrica desse tipo para recuperar o sinal e rejeitar parte da interferência. [R3](#r3)

Para essa estratégia funcionar bem, os dois caminhos precisam oferecer condições elétricas equivalentes em relação à referência. Essa simetria é parte do balanceamento. Se a interferência entrar de maneira diferente em cada lado, sobra mais dela na comparação. Por isso, o resultado depende da saída, do cabo e da entrada trabalhando juntos — o formato do plugue não faz esse trabalho sozinho.

Algumas saídas enviam o áudio com polaridades opostas pelos dois condutores. Outras equilibram as impedâncias, mas só enviam áudio por um deles. Ambas podem fazer parte de ligações balanceadas. Portanto, a explicação “um sinal normal e outro invertido” é um exemplo de funcionamento, não a definição completa. [R3](#r3)

Conectores iguais podem ter usos diferentes. Um XLR não garante sozinho que o circuito seja balanceado. Um TRS, o plugue com três contatos, pode transportar um canal mono balanceado ou, em outra ligação, estéreo. É a função das entradas e saídas que determina o que passa por ele.

## Para quem quer ir mais fundo

Microfones dinâmicos e condensadores usam princípios de conversão diferentes, explicados em [BTS-A02](../BTS-A02/article.md). Não são automaticamente versões de menor e maior qualidade. A **sensibilidade** informa quanta saída elétrica se obtém para uma pressão sonora definida; não mede a capacidade de ouvir só uma fonte distante. Resposta em frequência e direcionalidade são outras características, com funções diferentes. [R1](#r1)

Uma DI passiva pode usar transformador; uma ativa usa eletrônica alimentada. Para fontes como captadores piezoelétricos — comuns em alguns instrumentos acústicos e sensíveis ao movimento ou à deformação de sua estrutura — a escolha da impedância de entrada merece atenção particular. Ativa e passiva não são uma classificação universal de melhor e pior. [R2](#r2)

Muitos condensadores e algumas DIs ativas usam **phantom power**: alimentação enviada pela conexão de áudio apropriada, pelos condutores de sinal em relação à referência. Ela precisa ser compatível com o dispositivo. Não é intercambiável com a alimentação de um pedal nem com o *bias*, outro tipo de alimentação usado por certos microfones, como alguns de lapela. [R5](#r5)

A conta ideal permite acompanhar o que desaparece. Suponha uma saída que envie o sinal com polaridades opostas: numa entrada chega `s + n`; na outra, `−s + n`. A letra `s` é o sinal desejado, e `n` é a mesma interferência. Ao calcular a diferença, o primeiro n encontra um n igual sendo subtraído e se anula. As duas contribuições de sinal, por sua vez, se reforçam: o resultado é `2s`.

Na prática, a igualdade não é perfeita. A interferência pode chegar diferente, e o circuito tem seus próprios limites. A **CMRR**, ou rejeição de modo comum, descreve a capacidade de reduzir essa parte compartilhada. Para comparar seus valores, precisamos das condições de teste — frequência e impedâncias incluídas. O princípio ajuda a entender por que a ligação funciona; o número de um teste não se transfere automaticamente a qualquer cabo no palco. [R4](#r4)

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
