# O que a caixa e o alto-falante fazem com o timbre?

> Por que o mesmo amplificador pode soar diferente quando muda a caixa ou a posição de escuta?

<!-- BTS-A08; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Você mantém o amplificador e os ajustes, mas escuta o sistema de frente e depois se desloca para o lado. O resultado pode mudar. Trocar a caixa também pode alterar o equilíbrio de graves, médios e agudos. O sinal elétrico não determina sozinho uma reprodução idêntica em qualquer posição.

Chegamos ao trecho final do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico): depois da [potência](../BTS-A07/article.md), o alto-falante e o gabinete transformam e irradiam energia; o ambiente e a posição do ouvinte participam da escuta.

## Comece pela experiência de escuta

Você conhece a diferença entre conversar de frente com alguém e ouvi-lo de outro ponto de uma sala. A pessoa continua falando, mas direção, distância e reflexões mudam o que chega. Com uma caixa, também importa **onde você está ouvindo**.

O modelo aqui é o próprio percurso físico, sem uma metáfora adicional: a potência movimenta o alto-falante; alto-falante e gabinete irradiam; o ambiente combina som direto e reflexões. Uma especificação da caixa não descreve sozinha toda posição da sala.

Se o timbre parece mais fechado ao sair da frente do amplificador, não conclua imediatamente que o pedal perdeu agudos. A posição de escuta e o sistema de reprodução são parte da comparação. Essa leitura prática vem antes de impedância, sensibilidade e watts.

```mermaid
flowchart TD
    A["Saída de potência"] --> B["Bobina e conjunto móvel"]
    B -. "movimento e pressão" .-> C["Irradiação com o gabinete"]
    C -. "som direto e reflexões" .-> O["Posição de escuta"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o gabinete não é uma etapa eletrônica posterior ao cone. O desenho separa funções para explicar a transição entre eletricidade, movimento e som.

## O que é e por que importa

Um alto-falante dinâmico utiliza a corrente em uma bobina e um campo magnético para gerar movimento do conjunto móvel. Esse movimento interage com o ar. Massa, suspensão, geometria e montagem participam da resposta. Um sistema de guitarra pode ter uma resposta deliberadamente distante da reprodução plana de um monitor. [R1](#r1)

**Resposta em frequência** informa como o sistema responde em diferentes frequências sob condições especificadas. Não descreve, sozinha, todos os efeitos de nível, distorção, tempo e direção. A mesma curva não representa necessariamente o som em qualquer ponto da sala.

## Como funciona

### Alto-falante e gabinete trabalham juntos

O gabinete controla a interação entre a radiação frontal e traseira e modifica as condições mecânicas e acústicas do sistema. Projetos abertos, fechados e com dutos têm comportamentos distintos. Volume interno e construção também contam. Não existe uma única “curva de caixa fechada” que explique todos os produtos. [R2](#r2)

É inadequado reduzir a diferença a uma lista fixa como “aberta sempre tem menos graves”. A comparação depende de dimensões, alto-falante, posição, frequência e ambiente. O nome da arquitetura ajuda a formular a pergunta; não substitui suas condições.

### Ressonâncias e direção

Uma **ressonância** é uma região de resposta associada à dinâmica do sistema. Pode afetar magnitude, fase e decaimento. Não é simplesmente um defeito a eliminar em todo instrumento: sistemas musicais usam ressonâncias, mas elas precisam ser compreendidas.

A radiação não permanece necessariamente igual em todas as direções. A posição de escuta e a orientação da caixa importam. Reflexões somam-se ao som direto com outros tempos de chegada, alterando o resultado no ambiente. [R3](#r3)

### Sensibilidade e potência são diferentes

**Sensibilidade** relaciona nível acústico a uma excitação e distância de referência, por exemplo uma condição de tensão ou potência especificada. **Potência admissível** descreve capacidade sob um método de teste; não é o nível acústico produzido nem promessa de operação sem distorção em qualquer frequência. Consulte a definição usada na ficha técnica. [R1](#r1)

## Exemplo prático: comparar sem misturar variáveis

Imagine duas caixas avaliadas com o mesmo amplificador. Para interpretar a diferença, registre:

| Condição | O que muda se ela não for controlada |
| --- | --- |
| Carga ligada ao amplificador | Pode mudar a operação da potência. |
| Posição, distância e direção de escuta | Muda a combinação de radiação e reflexões. |
| Nível de comparação | A percepção e a operação do conjunto podem mudar. |
| Alto-falante, gabinete e montagem | Define quais elementos foram realmente comparados. |

Essa lista explica as limitações de uma comparação já disponível; não exige um novo laboratório. Uma gravação de caixa também inclui o microfone e seu posicionamento, assunto de BTS-A09.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### A engenharia por trás: impedância da carga

Um alto-falante de impedância nominal 8 Ω não se comporta como resistor de 8 Ω em toda a faixa. A impedância varia com frequência e com os efeitos elétricos e mecânicos. O valor nominal ajuda a especificar compatibilidade, mas não substitui a curva ou as instruções do amplificador. [R4](#r4)

Para **duas cargas resistivas ideais iguais** de 8 Ω, a associação em série produz 16 Ω; em paralelo, 4 Ω. O cálculo do paralelo é `1/Req = 1/8 + 1/8`. Isso não é uma instrução para refazer a ligação de uma caixa: potência distribuída, polaridade, impedância real e limites do amplificador também precisam ser verificados.

## Mitos e equívocos comuns

**“Uma caixa de 100 W sempre soa mais alta que uma de 50 W.”** Os números podem informar capacidade, não eficiência de conversão ou nível na posição de escuta.

**“Basta respeitar os watts.”** A carga admitida, as conexões e as condições de uso também importam. Siga o manual do amplificador e da caixa; não trate uma regra resumida de impedância como universal. [R4](#r4)

## O que aprendemos

O timbre ouvido resulta do conjunto potência, alto-falante, gabinete e ambiente. Impedância, sensibilidade e potência admissível respondem a perguntas diferentes. A posição de escuta faz parte das condições de qualquer comparação.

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
