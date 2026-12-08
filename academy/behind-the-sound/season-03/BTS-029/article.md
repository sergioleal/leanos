# O que causa estalos e dropouts?

> Como uma sessão que parece leve pode perder o áudio no meio de uma nota?

<!-- BTS-029; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08; estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha em publication.md. -->

O acorde está soando, a indicação de CPU parece tranquila e um estalo corta a sustentação. Você repete a frase e tudo funciona. A tentação é procurar uma peça que esteja sempre lenta, mas o áudio pode ter falhado por uma demora breve, justamente na hora em que faltou margem.

A saída precisa de amostras continuamente. Ela não pode suspender o tempo da música enquanto o computador termina outra tarefa. Se o material necessário não estiver disponível, o sistema terá de lidar com essa ausência.

## Quando falta áudio — e quando falta espaço

Na reprodução, o programa prepara dados que serão consumidos. Se o consumidor alcança uma posição para a qual ainda não há áudio válido, ocorre um **underrun**: faltaram dados a tempo. Na captura, a situação se inverte. O equipamento continua produzindo amostras, mas elas não são retiradas com rapidez suficiente; quando o espaço disponível se esgota, ocorre um **overrun**. ALSA reúne essas condições no estado XRUN. [R1](#r1)

É como acompanhar uma partitura em que alguém ainda está escrevendo os próximos compassos: não basta saber que a pessoa escreve depressa na maior parte do tempo. O trecho seguinte precisa estar pronto antes de você chegar a ele. A comparação serve para o prazo; no computador, quem recebe e entrega são etapas de dados, com buffers de capacidade finita.

```mermaid
flowchart TD
    R["Próximo trecho é necessário"] --> D["Dados válidos chegaram a tempo"]
    D --> C["Reprodução continua"]
    R --> F["Dados necessários ainda ausentes"]
    F --> T["Tratamento da falha pelo sistema"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    classDef erro fill:#141416,stroke:#E85B5B,color:#F6F6F2;
    class F,T erro;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** os ramos são resultados alternativos. Repetir áudio, inserir silêncio ou interromper o fluxo são tratamentos possíveis, não uma sequência obrigatória nem uma promessa sobre como cada falha será ouvida.

Uma troca abrupta de valores pode produzir um estalo. Uma interrupção maior pode soar como corte ou silêncio. A forma audível depende do sinal e do que o equipamento faz ao falhar.

## A média da CPU não guarda o prazo

Imagine um trabalho que precisa terminar em 2 ms. Ele costuma levar 0,2 ms, mas uma ocasião leva 3 ms, incluindo suas esperas. A maioria das execuções rápidas não recupera o prazo daquela que terminou tarde.

Um medidor de CPU pode resumir um intervalo maior, vários núcleos ou outro tipo de carga. Ele não precisa representar a margem disponível para a entrega mais urgente. A orientação de callbacks do PortAudio destaca que operações aparentemente pequenas podem ter duração imprevisível no contexto de áudio. [R2](#r2)

Aumentar o buffer pode dar margem para uma demora e fazer a falha desaparecer. Isso é uma pista sobre o comportamento temporal, mas não identifica sozinho sua causa. A demora pode envolver execução, agendamento, acesso a dados, driver ou transporte.

## O ouvido encontra o problema; o diagnóstico precisa de mais pistas

Estalos também podem vir de clipping, mau contato, sincronização digital incorreta ou mudanças bruscas no próprio processamento. A documentação de clock da Focusrite explica por que ligações digitais precisam de referências compatíveis. [R3](#r3) Ouvir “um clique” não permite concluir automaticamente “CPU insuficiente”.

Procure uma relação repetível: o problema começa ao ativar um efeito, mudar a taxa, usar uma entrada digital ou acrescentar carga? Um contador de XRUN pode confirmar uma falha de fluxo naquela camada. Ainda não explica qual componente provocou a demora.

## Para quem quer ir mais fundo

Cruze registros de falha, carga, configuração e tempos de execução ou entrega. Verifique se as marcas de tempo realmente representam o evento investigado e considere o custo da própria instrumentação. Um contador zerado numa camada não prova que nenhuma outra camada perdeu dados.

Na captura, aumentar espaço adia o esgotamento, mas não resolve uma situação em que o consumidor permanece mais lento que o produtor. Na saída, material previamente guardado cobre pausas limitadas; não cria as amostras futuras da sua guitarra.

O ajuste útil recupera continuidade sob a carga que será usada. Se ele apenas faz o medidor parecer mais baixo ou desloca a falha para depois, o trecho seguinte da música continua sem garantia de chegar.

## Próximos conteúdos

[Anterior: o que é jitter temporal?](../BTS-028/article.md) · [Próximo: o limite físico da latência](../BTS-030/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo temporal hipotético; nenhum diagnóstico ou benchmark de máquina específica.

### R1

ALSA Project. [PCM interface](https://www.alsa-project.org/alsa-doc/alsa-lib/pcm.html). Reprodução, captura, underrun, overrun e XRUN.

### R2

PortAudio. [Writing a Callback Function](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html). Restrições temporais do callback; sem atribuir toda falha à CPU.

### R3

Focusrite. [Understanding Clocking](https://support.focusrite.com/hc/en-gb/articles/25754947671314-Understanding-Clocking). Referências de clock em ligações digitais e problemas de sincronização.
