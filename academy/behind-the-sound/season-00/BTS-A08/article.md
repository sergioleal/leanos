# O que a caixa e o alto-falante fazem com o timbre?

> Por que o mesmo amplificador pode soar diferente quando muda a caixa ou a posição de escuta?

<!-- BTS-A08; Behind the Sound; Temporada 0; versão 0.3; 2026-12-08;
estado Revisão concluída; publicação direta autorizada. Metadados e histórico em publication.md. -->

O amplificador está no chão, apontado para suas pernas. De onde você toca, a guitarra parece fechada. Ao se abaixar diante da caixa, aparecem agudos que pareciam ter sumido.

Nenhum botão mudou. Mudou o ponto de escuta. Esse pequeno deslocamento já revela que a caixa não envia exatamente o mesmo equilíbrio sonoro para toda a sala.

## O último trecho também faz o timbre

O [amplificador de potência](../BTS-A07/article.md) fornece energia elétrica ao alto-falante. Num modelo dinâmico, a corrente na bobina e o campo magnético produzem movimento do conjunto móvel. Esse movimento interage com o ar e gera som. Massa, suspensão, geometria e montagem ajudam a definir sua resposta. [R1](#r1)

```mermaid
flowchart TD
    A["Saída de potência"] --> B["Bobina e conjunto móvel"]
    B -. "movimento e pressão" .-> C["Irradiação com o gabinete"]
    C -. "som direto e reflexões" .-> O["Posição de escuta"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual:** a ligação elétrica aciona o movimento; as setas tracejadas mostram a reprodução acústica e a chegada ao ouvinte. O gabinete atua junto ao alto-falante, não como um circuito colocado depois do cone.

Uma caixa de guitarra participa da construção do timbre. O gabinete influencia a interação entre a radiação frontal e a traseira do alto-falante e altera suas condições de funcionamento. Tamanho, montagem e projetos abertos, fechados ou com dutos podem produzir respostas diferentes. [R2](#r2)

É tentador resumir tudo em frases como “caixa aberta tem menos graves”. Só que a comparação depende do alto-falante, do volume interno, da posição e da frequência observada. O nome do projeto não substitui essas condições.

## O que a sala acrescenta

Do lugar em que você ouve, chega som direto e também som refletido. As reflexões percorrem outras distâncias e se combinam de maneiras diferentes conforme a frequência. Mudar a posição da caixa ou do ouvinte pode alterar essa combinação. [R3](#r3)

As **ressonâncias** também participam da resposta: certas regiões são reforçadas ou demoram mais a decair por causa da dinâmica do sistema. Instrumentos musicais usam ressonâncias o tempo todo. Na reprodução, interessa reconhecer como elas contribuem para o resultado, em vez de tratá-las automaticamente como defeito.

Uma curva de **resposta em frequência** mostra a relação entre frequências numa condição definida. Ela é útil, mas não descreve sozinha toda direção, nível ou posição de uma sala. Uma gravação da caixa acrescenta ainda o microfone e o local em que ele foi colocado.

## Por que os watts não contam tudo

A potência admissível do alto-falante informa uma capacidade sob um método de teste. Sua **sensibilidade** relaciona o nível acústico produzido a um sinal de entrada e uma distância de referência. Uma especificação diz quanto ele suporta em certas condições; a outra ajuda a entender quanto som ele produz com uma entrada definida. [R1](#r1)

Assim, uma caixa marcada como 100 W não precisa soar mais alta que outra de 50 W. É necessário saber o que esses números significam e como os conjuntos estão sendo usados.

Se você compara duas caixas, tente não mudar junto o ponto de escuta e o nível. Confira também a carga conectada ao amplificador, porque ela pode alterar a operação da potência. Caso uma gravação já existente seja a comparação, procure essas informações: sem elas, parte da diferença pode vir da captura ou do ambiente.

Para quem toca, isso evita uma busca frustrante pelo ajuste de agudos que compense tudo. Às vezes a diferença mais evidente está diante da caixa, e não no pedal que acabou de ser ligado.

## Para quem quer ir mais fundo

Um alto-falante de impedância nominal 8 Ω não é um resistor de 8 Ω em todas as frequências. A impedância varia com os efeitos elétricos e mecânicos do conjunto. O valor nominal ajuda a indicar compatibilidade, mas deve ser lido junto às instruções do amplificador. [R4](#r4)

Duas resistências ideais de 8 Ω em série somam 16 Ω. Em paralelo, `1/Req = 1/8 + 1/8`, resultando em 4 Ω. Uma caixa real exige considerar também potência distribuída, polaridade, impedância variável e limites da amplificação. Essa conta não é uma instrução para refazer a ligação dos alto-falantes.

Respeitar apenas os watts não basta. As condições de carga e as conexões admitidas pelo fabricante continuam valendo, mesmo quando a mudança procurada é somente de timbre. [R4](#r4)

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
