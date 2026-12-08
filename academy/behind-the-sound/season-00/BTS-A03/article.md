# O que realmente viaja pelo cabo do instrumento?

> Por que trocar o comprimento do cabo pode mudar os agudos de uma guitarra?

<!-- BTS-A03; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

No meio do ensaio, você troca o cabo curto por um mais longo. A guitarra e o amplificador continuam nos mesmos ajustes, mas a palhetada parece ter perdido um pouco do brilho. O cabo não tem controle de tonalidade. Então de onde veio a mudança?

Ela nasce da ligação entre o [captador](../BTS-A02/article.md), o cabo e a entrada do próximo equipamento. O cabo participa do circuito. Dependendo dessa combinação, ele pode mudar o equilíbrio de frequências que chega ao amplificador. [R3](#r3)

## Por que os agudos podem mudar

Dentro do cabo há condutores separados por um isolante. Essa disposição permite armazenar e devolver carga elétrica; a propriedade envolvida é a **capacitância**. Ela faz parte do comportamento do cabo mesmo quando sua única função aparente é conectar dois aparelhos.

Quanto mais rapidamente a tensão varia, maior pode ser a corrente envolvida em carregar e descarregar essa capacitância. A saída de uma guitarra passiva tem suas próprias limitações e responde de maneiras diferentes conforme a frequência. A ligação inteira, portanto, pode deixar de apresentar o mesmo equilíbrio de graves, médios e agudos. [R1](#r1) [R3](#r3)

Isso não significa que o cabo simplesmente consuma os agudos. A bobina do captador também participa: junto às capacitâncias e às perdas do circuito, pode criar uma região de destaque na resposta, uma **ressonância**. Trocar o cabo pode deslocar ou alterar esse destaque. O resultado pode ser percebido como mais brilho, menos brilho ou outra ênfase no timbre.

O comprimento importa porque costuma aumentar a capacitância total, mas não conta a história toda. Cabos de mesmo comprimento podem ter capacitâncias diferentes, e o mesmo cabo pode influenciar de outra forma uma guitarra com eletrônica ativa. Até a posição do volume do instrumento muda a rede ligada ao captador. [R3](#r3)

## O que muda com um buffer

Se um pedal com buffer entra no começo da cadeia, a guitarra passa a alimentar sua entrada. A saída desse circuito, por sua vez, alimenta o trecho seguinte. Um buffer bem projetado pode receber o sinal com pouco carregamento do captador e acionar o cabo posterior com uma impedância de saída baixa. [R4](#r4)

**Impedância** é o nome da relação entre tensão e corrente num sinal alternado. Para o músico, sua importância aqui é a interação: uma entrada que exige pouco da fonte tende a carregar menos a saída do instrumento. Isso não exige aumentar o volume do sinal. [R2](#r2)

É por esse motivo que o trecho depois do buffer pode afetar muito menos o captador. O cabo entre a guitarra e a entrada do buffer, porém, continua fazendo parte da ligação original. O circuito não recupera automaticamente o que já foi alterado antes dele.

O bypass também entra nessa conta. Quando um pedal em true bypass é desligado, seu circuito de efeito pode sair do percurso, mas os cabos continuam conectados. Num bypass com buffer, um estágio eletrônico permanece no caminho. Nenhuma dessas opções vence em qualquer combinação de instrumento e equipamentos. [R4](#r4)

## Uma comparação que vale a pena fazer

Se dois cabos parecem soar diferentes, mantenha a mesma guitarra, o mesmo ajuste de volume e a mesma entrada. Observe também se o primeiro pedal mantém um buffer ativo. Se essas condições mudam junto com o cabo, fica difícil saber o que você está ouvindo.

Uma guitarra passiva ligada diretamente ao amplificador e a mesma guitarra passando por uma saída ativa não oferecem necessariamente a mesma condição ao cabo. Por isso não há uma quantidade universal de agudos perdida por metro, nem um único comprimento ideal para todo rig.

Na hora de interpretar a mudança, interessa menos atribuir um “som” isolado ao cabo e mais reconhecer a ligação em que ele está trabalhando.

## Para quem quer ir mais fundo

Tensão é diferença de potencial, medida em volts; corrente é fluxo de carga elétrica, em amperes. A impedância, expressa em ohms, relaciona essas grandezas e pode variar com a frequência. Ela inclui efeitos de resistência, capacitância e indutância, não apenas a resistência de um fio.

Um modelo do captador pode reunir uma fonte de tensão, a resistência e a indutância de sua bobina. As capacitâncias do captador e do cabo, os controles e a entrada completam a carga. Em ligações de sinal, uma impedância de entrada bem maior que a de saída costuma reduzir o carregamento. Isso não é uma regra para conectar potência a alto-falantes; esse caso aparece em [BTS-A08](../BTS-A08/article.md). [R1](#r1) [R2](#r2)

### Figura 2 — O modelo elétrico simplificado

```mermaid
flowchart TD
    F["Fonte do captador"] --> Z["Bobina: R e L"]
    Z --> N["Saída"]
    N --> C["Capacitâncias"]
    N --> E["Controles e entrada"]
    classDef default fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    linkStyle default stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** R indica resistência; L, indutância. Os ramos finais compartilham um retorno omitido no desenho. A capacitância do cabo aparece ligada entre condutor e retorno, não em série com o sinal. A fiação completa depende do instrumento.

Se substituirmos a fonte por uma resistência `R` e a carga por uma capacitância `C`, supondo uma entrada de resistência muito alta, teremos um passa-baixas RC: `fc = 1 / (2πRC)`.

Com `R = 20 kΩ` e `C = 500 pF`, o corte calculado é aproximadamente 15,9 kHz. Com 1.000 pF, cai para 7,96 kHz. Nesse ponto, a amplitude é cerca de 0,707 do valor em baixa frequência, ou −3 dB.

São valores ilustrativos. A conta mostra o efeito de R e C nesse modelo, mas não prevê sozinha a resposta da guitarra: deixa de fora a indutância, parte dos controles e a entrada real. Também não é uma medição de cabos. [R3](#r3)

## Próximos conteúdos

[Anterior: som e sinal](../BTS-A02/article.md) · [Próximo: ganho e níveis](../BTS-A04/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Modelo RC e números calculados pela Academy; sem ensaio de cabos.

### R1

Rod Elliott. [Magnetic Pickups for Guitar and Bass](https://sound-au.com/articles/pickups.htm), §2, circuito equivalente. Resistência, indutância, capacitância e ressonância do captador.

### R2

Dennis Bohn / Rane. *Audio Specifications*, RaneNote 145, 2000. [PDF](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seção “Input & Output Impedance”. Interligação de sinal com impedância de entrada elevada em relação à saída.

### R3

Rod Elliott. *Project 214: Zero Capacitance Guitar Lead*. Maio de 2021. [Documento](https://sound-au.com/project214.htm), introdução. Interação de capacitância do cabo, captador e controles; o projeto eletrônico não é uma atividade proposta ao leitor.

### R4

Paul White / Roland. [The truth about true bypass and buffered guitar pedals](https://www.roland.com/uk/blog/the-truth-about-true-bypass-and-buffered-guitar-pedals/), discussão sobre bypass e baixa impedância de saída. Não adotamos a ideia de que um buffer resolve sozinho toda compatibilidade de nível.
