# Como funciona um amplificador de guitarra ou baixo?

> O que fazem o pré-amplificador, a potência e os controles que você vê no painel?

<!-- BTS-A07; Behind the Sound; Temporada 0; versão 0.5; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Há amplificadores que ficam mais distorcidos quando você aumenta o gain, mesmo com o master baixo. Em outros ajustes, a guitarra parece limpar ao tocar de leve e ganhar aspereza quando a palheta pesa. O painel está controlando como o sinal atravessa os circuitos, não apenas quanto som sai da caixa.

O amplificador também tem uma tarefa que a guitarra não pode cumprir sozinha: usar a energia da alimentação para mover o alto-falante. A forma desse movimento acompanha o sinal musical. [R1](#r1)

## O pré recebe a guitarra e participa do timbre

O **pré-amplificador**, ou pré, é a seção que recebe o sinal do instrumento. Ela pode aumentá-lo e modificar a proporção entre graves, médios e agudos. Num canal de drive, também pode levar o sinal à distorção.

Um estágio tem limites para a saída que consegue entregar. Perto desses limites, uma palhetada mais forte pode deixar de produzir apenas uma versão mais alta da palhetada leve: muda a forma do sinal e aparecem diferenças de timbre. É essa resposta à execução que o músico percebe quando diz que o amplificador reage à mão. [R1](#r1)

Você aumenta os médios e percebe que os outros ajustes parecem reagir de outra maneira. Isso pode vir do próprio circuito: em certos projetos, os controles interagem, em vez de funcionarem como três gavetas independentes. Pelo mesmo motivo, deixar tudo ao meio não garante um som sem alteração. O meio do botão é uma posição física; o que ela faz depende de como o amplificador foi construído.

Se um controle de master estiver depois de um pré que já distorce, ele pode reduzir o sinal entregue à potência sem retirar aquela distorção. Mas os nomes do painel não definem posições universais: gain, volume de canal e master podem agir de maneiras diferentes conforme o amplificador. É a distinção que desenvolvemos em [BTS-A04](../BTS-A04/article.md).

```mermaid
flowchart TD
    I["Entrada do instrumento"] --> P["Pré: ganho e formação do timbre"]
    P --> L["Inserção de efeitos: se existir"]
    L --> A["Estágio de potência"]
    A --> C["Carga: alto-falante e caixa"]
    F["Fonte de alimentação"] -. "energia" .-> A
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1,2,3 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** o pré recebe e modifica o sinal; a potência alimenta o alto-falante. A fonte fornece energia aos circuitos, embora o desenho destaque apenas sua ligação com a potência. A inserção de efeitos só existe nos equipamentos que oferecem esse recurso.

## Por que a potência precisa de uma caixa apropriada?

Uma saída de linha pode levar a execução até outro equipamento e, ainda assim, não conseguir mover uma caixa passiva. Receber uma informação e realizar o trabalho físico são exigências diferentes. Para fazer o cone ir e voltar, a potência precisa entregar tensão e corrente à caixa, acompanhando aquela informação musical.

O alto-falante conectado é chamado de **carga**. Suas características elétricas influenciam a corrente que o amplificador precisa fornecer. Se a exigência passar do que o projeto admite, o equipamento pode limitar a saída, acionar uma proteção ou sofrer dano. Perto de seus limites, a própria potência também pode acrescentar distorção e compressão. [R2](#r2)

É por isso que a saída marcada *speaker* tem outro papel que uma saída de linha. Ela se destina à carga adequada, nas condições indicadas pelo fabricante. Num **combo**, amplificação e alto-falante já ficam no mesmo conjunto. Num **cabeçote**, a caixa é externa, mas a exigência de compatibilidade continua. [R1](#r1)

É tentador usar os watts como uma previsão direta do volume no ensaio. Mas o número descreve potência num teste, com determinada carga e distorção admitida. O que chega ao ouvido ainda passa pelo alto-falante, pelo gabinete e pela sala. Duas montagens podem usar a mesma potência e produzir impressões bem diferentes, como veremos em [BTS-A08](../BTS-A08/article.md).

Amplificadores valvulados frequentemente precisam manter uma carga ligada mesmo quando você usa outra saída para gravar. Operação silenciosa só deve ser feita da maneira prevista no manual. Não retire a caixa durante o uso para experimentar. Preserve o terra de proteção e não abra o equipamento para investigar seu funcionamento. [R4](#r4)

## O que válvulas e transistores contam sobre o som

Válvulas e transistores são dispositivos que podem controlar a amplificação. Suas características participam da resposta, mas o som não vem de uma peça isolada. A alimentação, as ligações entre estágios e a carga também influenciam o resultado.

Por isso, “valvulado” e “transistorizado” não dizem sozinhos quanto o aparelho vai distorcer, como reagirá à palheta ou de que timbre você vai gostar. Um projeto de guitarra pode procurar bastante distorção; outro, bastante margem para tocar limpo. Amplificadores de baixo também variam entre essas propostas.

Classe A, AB e D são outra classificação, ligada à operação da potência. Não são nomes de timbre nem degraus de qualidade. Em especial, o D não quer dizer que o áudio tenha sido convertido em números digitais. [R3](#r3)

## Para quem quer ir mais fundo

A classificação acompanha como as peças de saída fazem o trabalho ao longo de cada oscilação. Na classe A, o dispositivo considerado continua conduzindo corrente durante o ciclo inteiro. Na classe AB, dispositivos compartilham partes do ciclo, com uma região de sobreposição: cada um conduz por mais de metade dele. Essa organização muda, entre outras coisas, quanto da energia da alimentação vira saída útil e quanto é perdido em calor.

Na classe D, a saída trabalha por chaveamento: os dispositivos alternam entre estados de condução, e a reprodução recupera o sinal desejado a partir dessa operação. O controle pode ser analógico. O chaveamento não é, por si só, uma conversão da música em valores digitais. [R3](#r3)

Para enxergar a exigência da carga numa conta simples, considere uma senoide aplicada a uma resistência ideal. A potência média é `P = VRMS²/R`. Com 20 V RMS em 8 Ω, são 50 W, com corrente de 2,5 A RMS.

Se fosse possível manter os mesmos 20 V RMS em 4 Ω, a corrente subiria para 5 A e a potência para 100 W. O amplificador real pode não sustentar isso: há limites de alimentação, corrente e aquecimento. Além disso, um alto-falante não é uma resistência constante.

A conta mostra o esforço extra: para manter a mesma tensão numa resistência menor, o amplificador teria de entregar mais corrente. O “se fosse possível” é essencial. Um aparelho real pode chegar ao limite antes disso; não basta trocar a caixa e esperar o dobro dos watts.

## Próximos conteúdos

[Anterior: ordem dos pedais](../BTS-A06/article.md) · [Próximo: caixa e alto-falante](../BTS-A08/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Cálculo de potência para carga resistiva ideal; não é especificação de um amplificador real.

### R1

Roland. [Inside a Guitar Amplifier – Part. 1](https://www.roland.com/uk/blog/inside-guitar-amplifier-part-1/), anatomia funcional e pré-amplificação. As arquiteturas descritas não são universais.

### R2

Rod Elliott. [Power Amp Classes](https://sound-au.com/articles/amp-classes.htm), classes, carga e condições de potência. Utilizado para diferenciar parâmetros elétricos de julgamentos de qualidade.

### R3

Analog Devices. [Types of Audio Amplifiers](https://www.analog.com/en/resources/technical-articles/types-of-audio-amplifiers.html), topologias A, AB e D. Não adotamos comparações de qualidade como propriedade obrigatória de uma classe.

### R4

Orange. *Product Manual: Dual Terror*. [Manual do fabricante, cópia pública](https://device.report/m/f5513080d24c05dbb31ee10b844b3e2dda498eac127662ba812fe4fb727c610f.pdf), instruções de carga e conexões de alto-falante. Exemplo de requisito específico; não transportar seus valores para outros amplificadores.
