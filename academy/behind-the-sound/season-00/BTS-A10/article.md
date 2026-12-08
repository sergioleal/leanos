# De onde vêm o ruído, o hum e a microfonia?

> Por que hiss, zumbido e apito exigem explicações e ações diferentes?

<!-- BTS-A10; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

A banda para, mas o sistema continua fazendo som. Pode ser um sopro discreto, um zumbido que muda quando você vira a guitarra ou um apito que cresce até alguém baixar o volume. O ouvido já oferece uma pista: esses sons não costumam ter a mesma origem.

## O sopro que o ganho revela

Ligue um drive com bastante ganho e escute o intervalo entre as notas. O sopro que antes passava despercebido pode ficar evidente. Parte dele já estava no sinal e foi amplificada; parte pode ter sido acrescentada pelos próprios circuitos.

Resistores produzem ruído térmico, e os componentes ativos também contribuem com ruído. A impedância da fonte e a faixa de frequências considerada afetam o resultado. Portanto, o último aparelho da cadeia não é necessariamente o culpado pelo sopro que sai da caixa. [R1](#r1)

A **relação sinal-ruído**, ou SNR, compara o sinal a esse ruído em condições definidas. Se você aumenta o volume depois que os dois já estão juntos, ambos crescem. A relação entre eles não melhora só porque tudo ficou mais alto. Para comparar valores de fabricantes, confira a referência, a largura de banda e a ponderação usadas na medida. [R2](#r2)

Um gate pode fechar a passagem durante as pausas. Isso deixa o silêncio mais limpo, mas o ruído pode continuar audível durante as notas. A causa que o produz permanece.

## Quando aparece um zumbido

Experimente lembrar de uma guitarra que fica mais silenciosa quando você muda de posição no palco. Esse comportamento sugere que a captação de interferência no instrumento ou perto dele merece investigação. Não prova, sozinho, qual componente está envolvido.

Campos elétricos e magnéticos e sinais de radiofrequência podem entrar no áudio por mecanismos diferentes. Blindagem e a disposição dos condutores ajudam em determinadas condições; não existe uma blindagem comum que resolva todo tipo de interferência. [R3](#r3)

O zumbido também pode surgir quando dois aparelhos passam a ser interligados. Havendo diferentes caminhos de referência elétrica, correntes podem circular por trajetos que perturbam o áudio. É uma das situações associadas a **loops de terra**, mas nem todo hum vem daí. Alimentação, indução e outros problemas podem produzir sintomas semelhantes.

Se o problema começou ao acrescentar um pedal, observe o que mudou junto: a fonte, os cabos, o ganho e as ligações entre os aparelhos. Faça uma alteração por vez, com a escuta em nível reduzido e usando as conexões normais do equipamento. Não abra aparelhos nem desconecte a carga do amplificador para procurar silêncio.

Um comando **ground lift** de um dispositivo apropriado atua na interligação de áudio. Ele não autoriza retirar o terra de proteção da tomada. Essa proteção deve permanecer. [R3](#r3)

## O apito que se alimenta sozinho

O cantor aproxima o microfone da caixa, e uma frequência começa a crescer. O microfone está captando parte do som que o próprio sistema reproduz. Esse som volta a ser amplificado, sai novamente pela caixa e retorna à captação. Dependendo do ganho e da fase em uma frequência, o ciclo pode sustentar a oscilação e fazê-la crescer até os limites do sistema. É a **realimentação acústica**, conhecida como microfonia. [R4](#r4)

```mermaid
flowchart TD
    M["Microfone"] --> A["Mesa e amplificação"]
    A --> C["Alto-falante"]
    C -. "som que retorna à captação" .-> R["Microfone capta novamente"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

O último bloco mostra uma nova passagem pelo mesmo microfone. A repetição desse percurso, e não a presença de outro aparelho, fecha o ciclo.

A frequência do apito depende do conjunto: microfone, caixa, posição e ambiente. Reduzir o ganho do caminho envolvido e mudar a posição da captação são ações diferentes de investigar uma fonte ruidosa. É por isso que tratar todo som indesejado como um único defeito costuma dar pouco resultado.

A guitarra também pode participar de um ciclo acústico: o som da caixa volta a excitar suas cordas ou outras partes do instrumento. Um guitarrista pode usar isso para sustentar uma nota. O mesmo mecanismo pode se tornar difícil de controlar em outro volume ou posição. E um apito pode ainda ter origem numa oscilação eletrônica, sem esse retorno pelo ar.

## Para quem quer ir mais fundo

Suponha 1 V RMS de sinal e 1 mV RMS de ruído, medidos na mesma banda. A relação sinal-ruído é `20 log10(1/0,001) = 60 dB`. Multiplicar ambos por dez mantém os mesmos 60 dB, desde que nenhum novo ruído ou limite entre no cálculo.

É um exemplo calculado, não uma medida de equipamento. Ele ajuda a explicar por que aumentar o ganho depois da captura pode deixar o sopro mais evidente sem melhorar a separação entre música e ruído.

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
