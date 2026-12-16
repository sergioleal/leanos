# O que a caixa e o alto-falante fazem com o timbre?

> Por que o mesmo amplificador pode soar diferente quando muda a caixa ou a posição de escuta?

<!-- BTS-A08; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

O amplificador está no chão, apontado para suas pernas. De onde você toca, a guitarra parece fechada. Ao se abaixar diante da caixa, aparecem agudos que pareciam ter sumido.

O ajuste não mudou; você passou a ouvir outra direção do alto-falante. Esse é um dos motivos pelos quais o som no lugar do músico pode ser diferente do que chega a alguém na plateia.

## O alto-falante também escolhe o que você ouve

No alto-falante dinâmico, uma bobina de fio fica num campo magnético e está ligada ao cone. A corrente do amplificador produz uma força que movimenta esse conjunto. O cone move o ar e cria as variações de pressão que ouvimos como som. [R1](#r1)

Ele não faz isso igualmente em todas as frequências e direções. O peso das partes móveis, sua suspensão, o formato e a montagem influenciam o resultado. Por isso o alto-falante não é apenas a última peça que torna o sinal audível: numa caixa de guitarra, participa fortemente do timbre.

```mermaid
flowchart TD
    A["Saída de potência"] --> B["Bobina e conjunto móvel"]
    B -. "movimento e pressão" .-> C["Irradiação com o gabinete"]
    C -. "som direto e reflexões" .-> O["Posição de escuta"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** a saída de potência aciona a bobina e o conjunto móvel. As setas tracejadas mostram o trecho acústico, incluindo o ambiente. O gabinete atua junto ao alto-falante; não é um circuito pelo qual o sinal passa depois do cone.

O cone também movimenta o ar atrás dele. A caixa decide o que acontece com essa parte do movimento: pode deixá-la sair por uma abertura, contê-la num volume fechado ou trabalhar com dutos. É por isso que o gabinete não serve apenas para carregar o alto-falante até o ensaio. Ele participa de como o conjunto responde, especialmente nos graves. [R2](#r2)

Isso não permite dar um único timbre a cada nome. Tamanho interno, alto-falante, montagem e posição continuam influenciando a resposta. Dizer apenas que uma caixa é aberta não basta para saber quanto grave ela terá comparada a outra.

## A nota pode mudar quando você muda de lugar

O som chega diretamente da caixa, mas também se reflete no chão, nas paredes e no teto. Cada reflexão percorre uma distância. Ao encontrar o som direto, pode reforçar certas frequências e reduzir outras, dependendo do lugar em que você ouve. [R3](#r3)

É uma razão para um grave parecer exagerado em um ponto da sala e fraco em outro. O músico pode tentar corrigir no equalizador algo que está ligado à posição de escuta. A correção feita para aquele ponto não será necessariamente a mesma para os demais.

Algumas vibrações encontram mais facilidade para crescer e permanecer. É a ideia de **ressonância**: num balanço, empurrões no ritmo certo ampliam o movimento; num sistema de áudio, determinadas frequências podem ser reforçadas ou demorar mais para desaparecer. Cada parte tem suas frequências favorecidas, que podem contribuir para o caráter do som ou incomodar em certas notas.

Uma curva de **resposta em frequência** ajuda a observar essas diferenças: mostra o quanto cada faixa aparece na saída para uma entrada e uma condição de teste definidas. Uma curva medida numa direção não descreve automaticamente todas as outras, nem prevê o resultado em qualquer sala.

Na gravação entra mais uma escolha: o ponto do microfone. Mover a captação muda a mistura de som direto e ambiente que será registrada. Uma caixa gravada não é ouvida sem intermediários: o microfone também faz parte daquela comparação.

## Uma caixa de 100 W toca mais alto que uma de 50 W?

Não necessariamente. A potência admissível informa o que o alto-falante pode suportar segundo um teste. Isso é diferente de informar quanto som ele produz com uma determinada entrada.

Para perguntar quanto som ele entrega, procure a **sensibilidade**. O teste fornece uma entrada de referência e mede o nível acústico numa distância definida. É como comparar o resultado usando o mesmo ponto de partida: dois alto-falantes podem receber a mesma potência e entregar níveis diferentes. A etiqueta que diz quanto um deles aguenta não diz, sozinha, qual será mais alto. [R1](#r1)

Ao comparar caixas, a posição e o nível precisam ser considerados junto com o timbre. Se uma estiver mais alta, mais perto ou apontada diretamente para você, a impressão já mudou antes de atribuir a diferença ao gabinete. Se a comparação vier de gravações, microfone e posição de captura também precisam entrar na conta.

A ligação elétrica é outra parte da escolha. A caixa precisa ser compatível com a potência que a alimenta, não apenas soar como você deseja.

## Para quem quer ir mais fundo

O “8 Ω” da etiqueta é uma referência **nominal**, útil para escolher uma ligação compatível. Se observarmos a relação entre tensão e corrente em frequências diferentes, ela não fica parada em oito: bobina e partes móveis participam da resposta. Por isso, o alto-falante real não se comporta como um resistor fixo, mesmo quando usamos esse modelo para começar uma conta. [R4](#r4)

Podemos calcular associações usando resistências ideais para entender a diferença entre série e paralelo. Duas de 8 Ω em série somam 16 Ω. Em paralelo, cada uma forma um caminho entre os mesmos pontos: `1/Req = 1/8 + 1/8`, o que dá 4 Ω.

A conta não é uma instrução para refazer a fiação de uma caixa. Alto-falantes reais têm impedância variável; a ligação também afeta distribuição de potência e polaridade. Os requisitos da saída do amplificador e do conjunto precisam ser conferidos na documentação. [R4](#r4)

## Próximos conteúdos

[Anterior: amplificadores](../BTS-A07/article.md) · [Próximo: microfones e DI](../BTS-A09/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Associações de resistores calculadas para modelo ideal; sem medições acústicas.

### R1

Celestion. *Guitar Brochure 2024*. [PDF](https://celestion.com/wp-content/uploads/2024/01/Guitar_Brochure_2024.pdf), tabelas de especificações e respostas de frequência. Mostra a distinção entre potência, sensibilidade, impedância e resposta; dados de produtos específicos não são universais.

### R2

Celestion. [Open Back or Closed Back Cabinet – Which is for Me?](https://celestion.com/blog/open-back-or-closed-back-cabinet-which-is-for-me/), construção e irradiação. Descrições subjetivas da fonte não são resultados medidos.

### R3

Shure. [Introduction to Recording and Sound Reinforcement](https://content-files.shure.com/Pubs/recording-and-sound-reinforcement/us_pro_al1568_recordingsound.pdf), discussão de som direto, reflexões e ambiente. Base para as condições de escuta.

### R4

Celestion. [Is Your Speaker Damaged?](https://celestion.com/blog/is-your-speaker-damaged/), distinção entre impedância nominal, resistência em corrente contínua e variação da impedância; [Impedance: Why It’s Important](https://celestion.com/blog/impedance-why-its-important/), compatibilidade de carga. A instrução aplicável é a do amplificador concreto.
