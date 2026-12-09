# Como funciona um compressor?

> Por que a mesma frase pode parecer mais firme depois de comprimida?

<!-- BTS-045; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Num baixo tocado com os dedos, uma nota pode saltar mais do que as vizinhas. Ao reduzir parte dessa diferença, um compressor pode deixar a frase mais uniforme. Com outra regulagem, pode destacar o começo das notas ou fazer o acompanhamento respirar junto com o bumbo.

Esses resultados vêm de uma ação comum: mudar a amplificação enquanto o áudio passa. O compressor observa o nível e decide quanto ganho aplicar. O efeito musical depende de como essa decisão acompanha a execução.

## O quanto passa do ponto

Em uma compressão descendente simples, o limiar indica a região acima da qual o ganho começa a diminuir. A razão, ou ratio, diz quanto de um aumento na entrada aparecerá na saída, depois que a resposta se estabilizar. [R1](#r1)

Vamos usar níveis ilustrativos em dBFS, referidos ao máximo digital. Com limiar em −18 dBFS e razão de 4:1, um nível de entrada em −10 dBFS está 8 dB acima do limiar. Esses 8 dB viram 2 dB acima na saída: −16 dBFS. Houve redução de 6 dB. É uma curva ideal com transição brusca no limiar, sinal sustentado e sem ganho de compensação; uma palhetada breve não precisa obedecer instantaneamente a essa conta.

A razão 4:1 não significa dividir por quatro o volume inteiro da gravação. No exemplo, ela atua sobre a diferença acima do limiar. Essa distinção ajuda a entender por que mudar o threshold pode transformar mais a frase do que mudar a razão sozinha.

```mermaid
flowchart TD
    I["Áudio de entrada"] --> G["Ganho controlado"]
    I --> D["Detector de nível"]
    D --> C["Curva e evolução do ganho"]
    C --> G
    G --> O["Áudio comprimido"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual de detecção pela entrada:** o controle acompanha o sinal e altera o ganho. Há também arquiteturas que observam a saída.

## A palhetada chega antes do corpo

O começo de uma nota pode ser muito mais breve do que sua sustentação. Se o ganho cair depressa, o compressor pode conter esse começo. Se cair de maneira mais lenta, parte do ataque pode atravessar antes de haver uma redução maior. Daí a possibilidade de a mesma ferramenta suavizar ou ressaltar a articulação.

Attack descreve a rapidez dessa resposta; não é, em geral, um cronômetro que espera terminar para só então ligar toda a compressão. Release governa a recuperação do ganho. Recuperar rápido ou permanecer reduzindo durante a próxima nota muda a relação entre elas. As definições e curvas dos controles variam entre projetos. [R1](#r1)

Depois de reduzir os trechos fortes, é possível elevar o conjunto com makeup gain, o ganho de compensação. As partes suaves também sobem com essa elevação e podem ficar mais presentes. Compressão e aumento de volume são etapas diferentes, mesmo quando o plugin oferece compensação automática.

## Para quem quer ir mais fundo

O detector pode reagir mais diretamente aos picos ou acompanhar uma medida suavizada da energia. Isso muda quanto uma pancada muito curta pesa na decisão. O knee modifica a transição em torno do limiar: a compressão pode entrar aos poucos em vez de mudar de inclinação num ponto único. [R1](#r1)

Um sinal externo também pode comandar a redução. Se o bumbo alimenta o detector de um compressor colocado no baixo, cada batida pode abaixar temporariamente o baixo. O áudio do bumbo não precisa ser misturado à saída do baixo: esse caminho é de controle. A conversa entre host e plugin precisa oferecer essa entrada, como discutido em [BTS-042](../BTS-042/article.md).

Escutar a frase inteira, incluindo os espaços entre notas, revela esse movimento do ganho. Um medidor parado num valor médio não mostra sozinho se a primeira nota perdeu o impacto ou se a recuperação está puxando o ruído entre as frases.

## Próximos conteúdos

[Anterior: equalizador](../BTS-044/article.md) · [Próximo: delay digital](../BTS-046/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Curva estática calculada, sem ensaio de plugin ou regulagem universal.

### R1

FabFilter. [Pro-C 2 — manual](https://www.fabfilter.com/downloads/pdf/help/ffproc2-manual.pdf). Controles de dinâmica, tempos e sidechain como exemplo documentado de implementação.
