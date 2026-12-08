# De onde vêm o ruído, o hum e a microfonia?

> Por que hiss, zumbido e apito exigem explicações e ações diferentes?

<!-- BTS-A10; Behind the Sound; Temporada 0; versão 0.4; 2026-12-08;
revisão de compreensão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

A banda para, mas o sistema continua fazendo som. Há um sopro constante. Em outro ensaio, é um zumbido que muda quando você vira a guitarra. E há o apito que cresce quando o microfone se aproxima da caixa.

Chamar tudo de ruído faz sentido numa conversa. Para descobrir o que está acontecendo, porém, essas diferenças são úteis: cada som pode apontar para um caminho de investigação.

## O sopro aparece quando a nota desaparece

Com bastante ganho num drive, um sopro discreto pode ficar evidente. Parte dele pode ter chegado junto com a guitarra; parte pode ter sido acrescentada pelo circuito. O amplificador recebe o conjunto. Por isso, o último aparelho da cadeia não é necessariamente onde o problema começou. [R1](#r1)

Durante uma nota forte, o sopro pode passar despercebido. Quando a nota vai diminuindo, ele começa a aparecer. A diferença entre o nível da música e o do ruído é justamente o que a **relação sinal-ruído**, ou SNR, procura expressar em condições de medição definidas. [R2](#r2)

Aumentar o volume depois que música e sopro já estão juntos aumenta os dois. Não cria uma separação melhor entre eles. Um gate pode atenuar a passagem durante as pausas, quando o sinal cai abaixo de um limiar, mas não retira seletivamente o ruído que acompanha as notas. Ele pode tornar o intervalo silencioso sem resolver a causa do sopro.

## O zumbido muda quando você se vira

Se a guitarra fica mais silenciosa em certa posição, existe uma pista de que o instrumento ou sua ligação está recebendo interferência do ambiente. A proximidade e a orientação em relação a outros equipamentos podem mudar essa captação.

Campos elétricos, magnéticos e sinais de radiofrequência podem interferir no circuito por mecanismos diferentes. A blindagem e a disposição dos condutores ajudam em determinadas condições, mas não bloqueiam toda forma de interferência com a mesma eficácia. Mudar de posição e ouvir a diferença ajuda a localizar uma relação; ainda não identifica sozinho um componente defeituoso. [R3](#r3)

Outro caso: o sistema estava silencioso e começou a zumbir quando dois aparelhos foram interligados. Cada aparelho usa pontos de referência para medir suas tensões. A ligação de áudio pode unir referências dos dois aparelhos; outras conexões podem criar mais um caminho entre eles. Uma corrente que circule por esses caminhos pode introduzir uma variação indesejada no áudio. É um dos problemas associados aos **loops de terra**. [R3](#r3)

Mas a existência de hum não prova que seja isso. Alimentação, indução e outras causas podem produzir sons parecidos. Se o zumbido começou ao acrescentar um pedal, observe também sua fonte, seus cabos e a mudança de ganho. Trocar várias coisas ao mesmo tempo pode até silenciar o sistema, mas deixa difícil saber qual delas fez diferença.

Faça comparações com o nível de escuta reduzido, usando controles e conexões normais. Não abra equipamentos nem retire a carga do amplificador para testar. Um comando **ground lift** apropriado atua na ligação de áudio; não é autorização para eliminar o terra de proteção da tomada. [R3](#r3)

## O apito que volta para o microfone

O microfone não capta apenas a voz: também pode receber parte do som da caixa que reproduz aquela voz. Esse som vira sinal elétrico, é amplificado e sai outra vez pela caixa. Se, em alguma frequência, cada volta reforçar suficientemente a anterior, um som pequeno pode crescer até virar o apito que domina a sala. Essa **realimentação acústica** é a microfonia. [R4](#r4)

```mermaid
flowchart TD
    M["Microfone"] --> A["Mesa e amplificação"]
    A --> C["Alto-falante"]
    C -. "som que retorna à captação" .-> R["Microfone capta novamente"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o último bloco é a nova captação pelo mesmo microfone. O percurso pode se repetir; não há um segundo microfone no fim da ligação. O desenho mostra uma volta para facilitar a leitura.

A posição do microfone, a direção da caixa, a sala e o ganho do caminho influenciam quais frequências podem crescer. Reduzir o ganho envolvido e mudar esse encontro acústico são ações ligadas ao mecanismo do apito. Uma fonte de pedal ruidosa exige outra investigação, mesmo que ambos os problemas incomodem no mesmo show.

Na guitarra, o som da caixa pode fazer as cordas vibrarem novamente. Essa vibração volta ao captador e ao amplificador, fechando outro ciclo acústico. É o feedback que um guitarrista pode usar para sustentar uma nota. A mesma ligação pode ficar difícil de controlar com outra posição ou volume.

Nem todo apito vem do ar voltando à captação: circuitos também podem oscilar eletronicamente. O som oferece pistas, mas ouvir uma frequência contínua não basta para declarar que um microfone está com defeito.

## Para quem quer ir mais fundo

Mesmo sem interferência externa, componentes acrescentam ruído. Resistores têm ruído térmico, relacionado à agitação das cargas; dispositivos ativos acrescentam outras contribuições. A impedância da fonte e a faixa de frequências considerada mudam o ruído observado. [R1](#r1)

Na medida de SNR, é preciso informar o sinal de referência, a largura de banda e a ponderação. A largura de banda determina quais frequências entram na medida; a ponderação atribui pesos diferentes a elas. Sem conhecer essas condições, comparar apenas o número em decibels pode levar a uma conclusão errada. [R2](#r2)

Num exemplo calculado, 1 V RMS de sinal e 1 mV RMS de ruído, medidos na mesma banda, dão `20 log10(1/0,001) = 60 dB`. Multiplicar ambos por dez mantém 60 dB, desde que nenhum novo ruído ou limite seja acrescentado. A conta mostra por que elevar tudo depois não melhora essa relação.

Na microfonia, não basta haver retorno acústico: o ganho e a relação de fase ao completar a volta precisam permitir o reforço numa frequência. A fase descreve como as oscilações se encontram. Dependendo desse encontro, elas podem se reforçar ou se reduzir, como no aprofundamento de [BTS-A02](../BTS-A02/article.md). O conjunto favorece algumas frequências mais que outras; não há um único apito obrigatório para todo sistema. [R4](#r4)

## Próximos conteúdos

[Anterior: microfones e DI](../BTS-A09/article.md) · [Próximo: latência analógica](../BTS-A11/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo de SNR calculado; os sintomas discutidos orientam hipóteses, não constituem diagnósticos medidos.

### R1

Analog Devices. [AN-940: Low Noise Amplifier Selection Guide for Optimal Noise Performance](https://www.analog.com/en/resources/app-notes/an-940.html), ruído térmico, tensão/corrente de ruído e banda.

### R2

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seção “S/N or SNR”. Referência, largura de banda e ponderação nas especificações.

### R3

Rane Technical Staff. [Sound System Interconnection](https://www.ranecommercial.com/legacy/note110.html), referências de sinal, loops, blindagem e preservação dos meios de aterramento de proteção. Não executar alterações internas com base neste artigo.

### R4

Gino Sigismondi / Shure. [Introduction to Recording and Sound Reinforcement](https://content-files.shure.com/Pubs/recording-and-sound-reinforcement/us_pro_al1568_recordingsound.pdf), seções de realimentação e ganho acústico. Fundamenta o ciclo microfone–amplificação–caixa–ambiente.
