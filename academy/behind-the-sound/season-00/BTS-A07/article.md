# Como funciona um amplificador de guitarra ou baixo?

> O que fazem o pré-amplificador, a potência e os controles que você vê no painel?

<!-- BTS-A07; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

Há um momento conhecido por quem regula um amplificador: o som começa a ganhar distorção, mas o volume ainda precisa caber no ensaio. Você mexe no gain, no volume do canal e no master, procurando manter a resposta ao toque sem encobrir a banda.

Esses controles podem agir em lugares diferentes. A guitarra entrega um sinal; o amplificador o prepara, pode transformá-lo e usa energia da alimentação para acionar o alto-falante. O caminho explica por que um ajuste muda principalmente o drive e outro pode baixar o resultado já distorcido. [R1](#r1)

## O que o pré faz com sua execução

O **pré-amplificador** recebe o sinal na entrada. Em amplificadores de instrumentos, ele costuma reunir ganho e controles de tonalidade; num canal de drive, vários estágios podem participar da saturação. Uma palhetada forte pode levar esses estágios mais perto dos limites do que uma nota tocada de leve, mudando a resposta.

Graves, médios e agudos nem sempre se comportam como controles independentes. Em certas redes de tonalidade, um ajuste influencia os outros. Também não é garantido que todos no meio correspondam a uma resposta plana. [R1](#r1)

O nome no painel dá uma pista, mas o circuito é que determina o efeito. Gain, volume de canal e master não têm posições universais em todos os projetos. Um master baixo pode deixar passar a distorção produzida no pré e reduzir a potência final.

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

**Esquema conceitual:** o sinal segue da entrada à carga. A alimentação fornece energia aos estágios ativos; o desenho destaca a potência e omite outras ligações de alimentação. O loop só existe nos equipamentos que o oferecem.

## A potência precisa trabalhar com a caixa

Depois do pré, o estágio de potência fornece tensão e corrente ao alto-falante. Perto dos limites, pode acrescentar distorção, compressão e mudanças ligadas à carga. Se a carga exigir mais do que o projeto admite, pode haver atuação de proteção ou dano. [R2](#r2)

Os watts descrevem potência sob condições: carga, distorção e método de medição precisam acompanhar o número. Eles não dizem sozinhos quanto volume você ouvirá na sala. O alto-falante, o gabinete e a posição de escuta entram nessa experiência, tema do [próximo artigo](../BTS-A08/article.md).

Num combo, pré, potência e alto-falante compartilham o equipamento. Num cabeçote, a caixa é externa. Nos dois casos, a amplificação precisa de uma carga apropriada. Uma saída marcada speaker não é uma saída comum de linha. [R1](#r1)

Amplificadores valvulados frequentemente precisam manter uma carga conectada mesmo ao usar uma saída de captura. Alguns projetos permitem operação silenciosa de outra forma, mas isso deve estar previsto no manual. Não é algo a descobrir desconectando a caixa com o equipamento em uso. Preserve o terra de proteção e não abra o amplificador para investigar o circuito. [R4](#r4)

## Válvula, transistor e o que esses nomes revelam

Válvulas e transistores podem controlar a amplificação. Eles participam do comportamento, mas uma dessas palavras na ficha técnica não conta tudo sobre o timbre. Alimentação, realimentação, carga e organização dos estágios também importam.

Classe A, AB e D descrevem aspectos da operação da potência. A letra D indica uma classe com estágio de saída chaveado; não significa que o som tenha sido necessariamente convertido em números. Há classe D com entrada e controle analógicos. Essas classes também não formam uma escala de qualidade sonora. [R3](#r3)

Guitarra e baixo podem pedir respostas diferentes, e os projetos variam. Não é obrigatório que todo amplificador de guitarra distorça, nem que um de baixo permaneça perfeitamente linear. Para entender um aparelho, vale ouvir e identificar como seus controles alteram a execução, sem esperar que uma única especificação explique toda a resposta.

## Para quem quer ir mais fundo

Para uma senoide aplicada a uma resistência ideal, a potência média é `P = VRMS²/R`. Com 20 V RMS em 8 Ω, são 50 W e 2,5 A RMS.

Mantendo idealmente a mesma tensão em 4 Ω, seriam 100 W e 5 A. Um amplificador real pode não conseguir sustentar essa condição: alimentação, dispositivos, dissipação e proteções impõem limites. O alto-falante real também não se comporta como uma resistência constante.

A conta mostra por que mudar a carga muda a exigência sobre a potência. Ela não autoriza concluir que qualquer amplificador dobrará os watts quando a impedância nominal cair pela metade.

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
