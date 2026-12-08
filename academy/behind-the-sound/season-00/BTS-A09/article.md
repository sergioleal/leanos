# Microfones, DI e conexões balanceadas

> Como levar voz, instrumento ou amplificador à mesa sem confundir captura com adaptação elétrica?

<!-- BTS-A09; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Na passagem de som, o técnico põe um microfone diante do amplificador de guitarra e liga o baixo a uma DI. As duas saídas chegam à mesa por cabos parecidos. Ainda assim, uma delas leva o som de um alto-falante no ambiente; a outra recebe o sinal elétrico do instrumento. Essa diferença já explica boa parte do que você vai ouvir na gravação.

## O que entrou na gravação?

O microfone transforma som em sinal elétrico. Diante de um amplificador, ele capta o resultado do pré, da potência, do alto-falante, do gabinete e da posição escolhida na sala. Mover o microfone alguns centímetros pode mudar o timbre sem mexer em nenhum controle do amplificador. [R1](#r1)

A **DI**, ou caixa de injeção direta, recebe um sinal que já é elétrico. Ela o adapta para outra entrada, frequentemente a entrada de microfone de uma mesa, por uma conexão balanceada. Uma DI comum ligada ao baixo não capta o som da caixa no ar. Por isso, gravar o instrumento direto e microfonar seu amplificador são escolhas de captura diferentes. [R2](#r2)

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

Os caminhos do desenho são alternativas, não ligações que servem para qualquer aparelho. Uma DI de instrumento não deve ser ligada a uma saída de potência sem que tenha sido projetada para isso.

Ao escolher um microfone, as palavras *dinâmico* e *condensador* descrevem princípios de funcionamento, não duas faixas de qualidade. Resposta em frequência, direcionalidade e posição ajudam a entender o que cada um vai captar. A sensibilidade informa a saída para uma pressão sonora definida; não significa que o microfone consegue escolher um som distante e ignorar o restante. [R1](#r1)

Um cardioide recebe mais som de certas direções e menos de outras. Essa resposta varia com a frequência, e nenhuma direção fica necessariamente imune ao som. Na prática, apontar o microfone e ajustar sua distância também muda quanto de sala, bateria e outras fontes entra na gravação.

## A DI certa para a fonte

DIs passivas podem usar transformador; as ativas usam eletrônica alimentada. Nenhum desses nomes garante a melhor escolha em toda situação. Um captador passivo, um piezoelétrico e uma saída de linha oferecem condições diferentes à entrada da DI. A impedância e o nível aceito precisam combinar com a fonte. [R2](#r2)

A saída **thru** permite, por exemplo, mandar o baixo ao amplificador enquanto a outra saída vai à mesa. Vale consultar como ela funciona: em muitos aparelhos é uma ligação em paralelo; em outros há um buffer. Isso muda a carga que o instrumento encontra.

Se você gravar o baixo pela DI e também microfonar a caixa, terá dois registros do mesmo instrumento, mas com timbres e tempos diferentes. Somá-los pode funcionar muito bem. Também pode enfraquecer algumas frequências, dependendo da polaridade e do atraso entre os percursos. Ouça a combinação, além de ouvir cada canal sozinho.

## O que o cabo balanceado ajuda a resolver

Em uma ligação balanceada, os dois condutores de sinal apresentam impedâncias equivalentes em relação à referência. A entrada receptora usa a diferença entre eles. Uma interferência que aparece de modo semelhante nos dois pode, assim, ser rejeitada. A rejeição tem limites: depende do circuito e das condições da ligação. [R3](#r3)

É comum encontrar a explicação de que um fio leva o sinal e o outro leva sua versão invertida. Essa é uma implementação possível, mas não a definição de balanceamento. Há saídas que equilibram as impedâncias sem enviar áudio pelos dois condutores.

O formato do conector também não resolve a questão. Um XLR não prova sozinho que a conexão seja balanceada; um TRS pode transportar um canal mono balanceado ou cumprir outra função, como estéreo. É preciso conhecer as entradas e saídas que ele liga.

A alimentação merece uma conferência à parte. Muitos condensadores e algumas DIs ativas usam **phantom power**, fornecido pelos condutores de áudio em relação à referência, numa ligação apropriada. Isso não é a alimentação de um pedal nem o *bias* de certos microfones de lapela. Confira a compatibilidade antes de conectar. [R5](#r5)

## Para quem quer ir mais fundo

Em um exemplo ideal de recepção diferencial, uma entrada recebe `s + n` e a outra, `−s + n`. A letra `s` representa o sinal; `n`, uma perturbação idêntica nas duas. Ao subtrair as entradas, o receptor obtém `2s`: a parcela comum desaparece.

Na ligação real, a interferência pode chegar de forma desigual e o receptor não é perfeito. A capacidade de rejeitar essa parcela comum é chamada **CMRR**. Para comparar especificações, é preciso conhecer a frequência e as condições de impedância e de teste. A conta ideal explica a rejeição; não informa quantos decibels qualquer cabo vai oferecer. [R4](#r4)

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
