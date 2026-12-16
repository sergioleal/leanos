# Como funciona um plugin de áudio?

> O que continua trabalhando quando você fecha a janela do efeito?

<!-- BTS-041; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Feche a janela de um delay enquanto a guitarra ainda está soando. As repetições continuam. A janela desapareceu, mas o trabalho com o áudio permaneceu: guardar o que entrou, recuperar trechos anteriores e misturá-los ao som que está chegando.

É uma boa pista para entender um plugin. Os botões são a parte com que conversamos. Por baixo deles existe um programa que recebe áudio, faz operações e devolve áudio. Outro programa organiza quando isso acontece: o host, que pode ser uma estação de gravação ou um aplicativo dedicado a tocar com efeitos.

## O próximo trecho da música

O host normalmente entrega pequenos trechos de áudio ao plugin, um depois do outro. Cada trecho contém números que representam o sinal ao longo do tempo: as amostras. O efeito precisa produzir a saída correspondente sem perder o prazo de reprodução. Esse trabalho por blocos apareceu em [Como um computador processa áudio?](../../season-04/BTS-032/article.md).

Uma operação simples seria multiplicar cada amostra por 0,5. O desenho do sinal permanece proporcional ao original, com metade da amplitude. Um delay precisa fazer mais: combinar a entrada com números recebidos antes. Um compressor acompanha a força do sinal e muda a amplificação ao longo da execução. O processamento dá a cada efeito seu comportamento; o formato do plugin organiza a conversa com o host. A documentação VST3 distingue essas responsabilidades de processamento e controle. [R1](#r1)

```mermaid
flowchart TD
    H["Host entrega um trecho"] --> P["Processamento do plugin"]
    C["Controles e automação"] --> P
    M["Histórico guardado"] --> P
    P --> S["Trecho de saída para o host"]
    P --> F["Histórico para o próximo trecho"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** áudio, controles e memória participam do processamento. A atualização do histórico foi desenhada para a próxima passagem, sem representar um retorno instantâneo.

## O efeito lembra

Toque uma nota e pare. O delay ainda tem a nota na memória. Se a cada bloco ele esquecesse tudo, as repetições seriam interrompidas nas fronteiras entre trechos. O mesmo vale para a cauda do reverb e para a redução de ganho que um compressor ainda está desfazendo.

Esse histórico faz parte do estado de execução. Já um preset costuma guardar regulagens e outros dados necessários para recuperar uma configuração. Abrir o mesmo preset não obriga o efeito a reconstruir exatamente a cauda de uma nota que você tocou antes de fechar a sessão. O que é salvo depende da implementação; há interfaces específicas para o host pedir e restaurar o estado persistente. [R2](#r2)

A automação também entra nessa conversa. Quando a sessão manda abrir gradualmente um filtro, o plugin recebe mudanças de controle ao longo do tempo. Como ele aplica e suaviza essas mudanças pode influenciar o som: saltar abruptamente entre valores e percorrer uma transição suave são comportamentos diferentes.

## Para quem quer ir mais fundo

O áudio pode continuar sendo calculado sem a interface gráfica aberta porque desenho de tela e processamento têm responsabilidades distintas. Isso não significa isolamento completo ou proteção automática contra falhas: o modo de carregar e executar o plugin depende do host e do padrão usado.

Há ainda dois tempos diferentes. Um efeito pode exigir muitas contas com o áudio já disponível. Outro pode precisar esperar áudio futuro antes de decidir o que fazer. Uma CPU mais rápida ajuda a terminar contas; não torna disponível uma nota que você ainda não tocou. A espera do algoritmo será o assunto de [BTS-054](../BTS-054/article.md).

## Próximos conteúdos

[Anterior: sistemas dedicados ao áudio](../../season-04/BTS-040/article.md) · [Próximo: VST3, AU, AAX, LV2 e CLAP](../BTS-042/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Exemplos conceituais; não houve execução ou comparação de plugins.

### R1

Steinberg. [VST 3 Developer Portal](https://steinbergmedia.github.io/vst3_dev_portal/). Integração entre host, processamento e controles.

### R2

JUCE. [AudioProcessor](https://docs.juce.com/master/classjuce_1_1AudioProcessor.html). Processamento por blocos e métodos para guardar e restaurar estado.
