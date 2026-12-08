# Microfones, DI e conexões balanceadas

> Como levar voz, instrumento ou amplificador à mesa sem confundir captura com adaptação elétrica?

<!-- BTS-A09; Behind the Sound; Temporada 0; versão 0.4; 2026-12-08;
revisão de compreensão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Na passagem de som, o técnico coloca um microfone diante da caixa de guitarra e liga o baixo a uma DI. Os dois sinais podem chegar à mesa por conectores XLR. Mas o que aconteceu antes desses conectores é bem diferente: o microfone ouviu um alto-falante no ambiente; a DI recebeu diretamente um sinal elétrico.

## O microfone registra o que chegou até ele

Diante da caixa, o microfone capta um som que já passou pelo amplificador, pelo alto-falante e pelo gabinete. O ar e a posição de captação também entram no resultado. Aproximar o microfone, afastá-lo ou movê-lo em frente ao alto-falante pode alterar bastante a gravação sem mudar a regulagem da guitarra. [R1](#r1)

Isso também vale para voz. O microfone recebe o som que chega ao seu diafragma, a membrana que responde às variações de pressão. Junto da voz, podem chegar bateria, reflexões da sala e caixas de retorno. Apontar o microfone ajuda a mudar a proporção entre essas fontes; não permite selecionar perfeitamente uma delas e apagar todas as outras.

Um padrão **cardioide**, por exemplo, recebe mais som de certas direções e menos de outras. A resposta muda com a frequência. É uma característica útil para posicionar a captação, sem transformar a região traseira num lugar onde som algum entra. [R1](#r1)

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

Num palco, cabos passam perto de outros cabos e equipamentos. Interferências podem se somar ao sinal durante a ligação. Uma conexão balanceada usa dois condutores de sinal e uma entrada que responde à diferença entre eles. Se uma interferência aparecer de maneira igual nos dois, ela pode ser rejeitada nessa diferença. [R3](#r3)

Isso não acontece apenas por ter dois fios. As impedâncias dos dois caminhos em relação à referência precisam ser equivalentes: essa simetria elétrica faz parte do balanceamento. A entrada também precisa receber adequadamente a diferença. A rejeição é uma propriedade do conjunto, não uma promessa do formato do plugue.

Algumas saídas enviam o áudio com polaridades opostas pelos dois condutores. Outras equilibram as impedâncias, mas só enviam áudio por um deles. Ambas podem fazer parte de ligações balanceadas. Portanto, a explicação “um sinal normal e outro invertido” é um exemplo de funcionamento, não a definição completa. [R3](#r3)

Conectores iguais podem ter usos diferentes. Um XLR não garante sozinho que o circuito seja balanceado. Um TRS, o plugue com três contatos, pode transportar um canal mono balanceado ou, em outra ligação, estéreo. É a função das entradas e saídas que determina o que passa por ele.

## Para quem quer ir mais fundo

Microfones dinâmicos e condensadores usam princípios de conversão diferentes, explicados em [BTS-A02](../BTS-A02/article.md). Não são automaticamente versões de menor e maior qualidade. A **sensibilidade** informa quanta saída elétrica se obtém para uma pressão sonora definida; não mede a capacidade de ouvir só uma fonte distante. Resposta em frequência e direcionalidade são outras características, com funções diferentes. [R1](#r1)

Uma DI passiva pode usar transformador; uma ativa usa eletrônica alimentada. Para fontes como captadores piezoelétricos — comuns em alguns instrumentos acústicos e sensíveis ao movimento ou à deformação de sua estrutura — a escolha da impedância de entrada merece atenção particular. Ativa e passiva não são uma classificação universal de melhor e pior. [R2](#r2)

Muitos condensadores e algumas DIs ativas usam **phantom power**: alimentação enviada pela conexão de áudio apropriada, pelos condutores de sinal em relação à referência. Ela precisa ser compatível com o dispositivo. Não é intercambiável com a alimentação de um pedal nem com o *bias*, outro tipo de alimentação usado por certos microfones, como alguns de lapela. [R5](#r5)

Para ver a rejeição de interferência numa conta ideal, suponha uma entrada com `s + n` e outra com `−s + n`. A letra `s` representa o sinal e `n`, a mesma interferência nas duas. Ao subtrair, obtemos `2s`: o sinal permanece, mas as duas parcelas iguais de interferência se anulam.

Na prática, elas podem chegar diferentes, e o circuito não subtrai de modo perfeito. A capacidade de rejeitar o que é comum às duas entradas é a **CMRR**, ou rejeição de modo comum. Uma especificação só pode ser comparada conhecendo frequência, impedâncias e condições de teste. A conta explica o princípio; não prevê a rejeição de um cabo qualquer. [R4](#r4)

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
