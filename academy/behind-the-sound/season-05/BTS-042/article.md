# VST3, AU, AAX, LV2 e CLAP

> Por que o mesmo efeito aparece em formatos diferentes no instalador?

<!-- BTS-042; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Você instala um compressor, abre o programa de gravação e ele não aparece na lista. O arquivo está no computador; falta saber se os dois sabem conversar.

Um plugin precisa receber áudio, informar suas entradas e saídas, aceitar comandos e devolver resultados. O host precisa saber como pedir tudo isso. O formato estabelece essa conversa. É parecido com combinar previamente quais conexões e comandos um equipamento oferece, só que aqui o acordo é entre programas.

## O acordo por trás do nome

VST3 é uma interface da Steinberg para integrar efeitos e instrumentos a hosts compatíveis. [R1](#r1) AU, de Audio Units, pertence às tecnologias de áudio da Apple; sua documentação inclui as gerações AUv2 e AUv3 e as formas de hospedá-las. [R2](#r2) AAX é o formato da Avid usado em aplicações como Pro Tools. [R3](#r3)

LV2 organiza um núcleo e extensões para acrescentar funções. [R4](#r4) CLAP também disponibiliza interfaces e extensões pelas quais plugin e host consultam recursos e trocam informações. [R5](#r5) Os cinco nomes apontam para maneiras de integração. Nenhum deles descreve, sozinho, a curva de um equalizador ou o som de uma distorção.

| Formato | Referência de integração |
| --- | --- |
| VST3 | Interface de plugins da Steinberg |
| AU | Audio Units nas plataformas Apple |
| AAX | Interface de plugins da Avid |
| LV2 | Núcleo extensível de plugins de áudio |
| CLAP | Interface extensível de plugins de áudio |

Esta tabela serve para reconhecer os nomes. A compatibilidade real precisa ser conferida nas versões do host e do plugin envolvidos.

```mermaid
flowchart TD
    H["Host compatível"] --> F["Conversa pelo formato"]
    F --> P["Plugin recebe áudio e controles"]
    P --> R["Resultado devolvido ao host"]
    E["Recursos aceitos pelos dois"] --> F
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** a integração depende do que os dois lados implementam. O formato faz a ponte; o processamento acontece dentro do plugin.

## Mesmo nome, outra porta de entrada

Um fabricante pode disponibilizar o mesmo equalizador em VST3 e AU, compartilhando o cálculo do áudio. Nessa situação, mudar o formato não cria automaticamente um timbre diferente. Mas o nome comercial também não prova que as versões sejam idênticas: modos, versões, regulagens e recursos podem mudar.

Pense na automação de um controle. O host precisa identificar esse controle, registrar suas mudanças e entregá-las no momento adequado. Se um recurso depende de uma extensão opcional, os dois precisam implementá-la. A existência da extensão na especificação não garante sua presença em qualquer combinação de programas.

Também entram nessa conta o sistema operacional e a arquitetura do computador. Um arquivo compilado para outra plataforma não passa a funcionar apenas porque usa um formato aceito. Essa outra camada foi desenvolvida em [ARM × x86 no áudio profissional](../../season-04/BTS-038/article.md).

## Para quem quer ir mais fundo

Separar processamento e comunicação ajuda a localizar um problema. Um host que nem consegue carregar o arquivo ainda não chegou a comparar o som do efeito. Um plugin que abre, mas não recebe a entrada lateral esperada, pode ter uma questão de configuração ou de recursos expostos nessa integração.

Recursos de áudio, eventos musicais, estado salvo e interface gráfica têm seus próprios mecanismos nos padrões. A arquitetura de execução também pode variar. Ser AU ou AAX não basta para deduzir em qual processo ou processador cada parte vai trabalhar; é preciso consultar aquela implementação e aquele host.

O formato, portanto, responde primeiro a uma pergunta prática: como este efeito participa desta sessão? Para entender o que ele faz com uma nota, precisamos abrir o processamento.

## Próximos conteúdos

[Anterior: como funciona um plugin?](../BTS-041/article.md) · [Próximo: noise gate](../BTS-043/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Documentação dos padrões, sem ranking ou teste comparativo.

### R1

Steinberg. [VST 3 Developer Portal](https://steinbergmedia.github.io/vst3_dev_portal/).

### R2

Apple. [Audio Unit v3 Plug-Ins](https://developer.apple.com/documentation/audiotoolbox/audio-unit-v3-plug-ins).

### R3

Avid. [AAX SDK](https://developer.avid.com/aax/).

### R4

LV2. [Apresentação do padrão](https://lv2plug.in/).

### R5

CLAP. [Audio Plugin API e extensões](https://github.com/free-audio/clap).
