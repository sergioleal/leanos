# O relógio do áudio digital

> Por que dois aparelhos ajustados para 48 kHz ainda podem precisar de sincronização?

<!-- BTS-009; Behind the Sound; Temporada 1; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você acrescenta um expansor digital à interface, seleciona 48 kHz nos dois e, mesmo assim, aparecem estalos. Os dois painéis mostram o mesmo número, mas isso não garante que os aparelhos estejam contando o tempo pela mesma referência.

Dois relógios de parede podem ser acertados para a mesma hora e começar a se afastar depois. O painel diz o que você escolheu; os osciladores físicos precisam manter esse ritmo de verdade. No áudio, mesmo uma diferença pequena acaba acumulando amostras a mais de um lado.

## Duas contagens quase iguais acabam se afastando

Na representação a 48 kHz, cada canal tem 48 mil amostras por segundo. O equipamento precisa de uma referência para manter esse ritmo. Dentro de uma arquitetura real, podem existir relógios mais rápidos e divisões dessa frequência, mas a sequência final precisa conservar a relação temporal prevista.

Agora imagine dois aparelhos independentes: um produz exatamente 48.000 instantes por segundo e outro, por hipótese, 48.001. A diferença é de apenas uma amostra por segundo. Depois de um minuto, um terá produzido sessenta a mais que o outro. Se eles precisam trocar áudio continuamente, alguém terá de tratar essa diferença.

Selecionar “48 kHz” nos dois menus não sincroniza fisicamente os osciladores. Numa ligação digital síncrona comum, um equipamento fornece a referência e os outros a seguem. A documentação de clock mostra esse papel de líder e seguidores e a possibilidade de levar a referência junto do áudio ou por outra conexão. [R1](#r1)

```mermaid
flowchart TD
    K["Uma referência escolhida"] -. "sincronização" .-> E["Expansor com conversão"]
    K -. "sincronização" .-> I["Interface receptora"]
    E --> I
    I --> C["Áudio para o computador"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** a referência é uma função que pode estar dentro de um dos aparelhos. As setas tracejadas mostram dependência de tempo, não dois cabos obrigatórios. A referência pode chegar embutida no transporte de áudio; o desenho não exige uma unidade externa de clock.

## O que passa pelo word clock?

Conexões como ADAT e S/PDIF podem transportar áudio digital com informação que permite recuperar a referência de tempo. O receptor pode seguir essa referência, desde que a configuração e o formato sejam compatíveis.

O **word clock** leva uma referência de sincronização por uma conexão dedicada. É como combinar o ritmo de trabalho sem carregar o material: as amostras ainda precisam de seu próprio caminho até a DAW. Para essa referência funcionar, cabo, distribuição e terminação devem seguir o projeto do equipamento. [R1](#r1)

O indicador de sincronização ajuda a verificar se o receptor acompanha a referência esperada. Um estalo, porém, não prova sozinho erro de clock. Falhas de cabo, perda de dados ou prazos de processamento também podem interromper o áudio. A configuração oferece uma hipótese que deve ser conferida, não um diagnóstico automático.

## Deriva, jitter e atraso são problemas diferentes

A diferença que se acumula entre dois relógios é uma questão de **deriva**. Há também pequenas variações na posição dos instantes em relação ao ritmo esperado: o **jitter** do clock.

No momento da conversão, medir um pouco antes ou depois pode produzir outro valor de tensão. Quanto mais rapidamente o sinal estiver mudando naquele ponto, maior pode ser o erro para a mesma diferença de tempo. O efeito depende da amplitude, das frequências presentes e do comportamento do clock; um número de jitter não é uma descrição completa do som. [R2](#r2)

Isso é diferente de a DAW receber um grupo de dados um pouco mais cedo ou mais tarde. Se a fila e o controle do dispositivo mantiverem as amostras disponíveis e o clock de conversão regular, a variação de chegada não precisa se transformar na mesma variação dos instantes de conversão. Se faltar dado ou um prazo for perdido, surge outro tipo de falha.

Também não é a mesma coisa que a latência fixa de um percurso. Um sistema pode atrasar o sinal por um tempo estável sem alterar o espaçamento entre os instantes. Não se deve chamar todo atraso ou estalo de jitter de conversão.

## Um clock externo melhora qualquer interface?

Seguir uma referência externa é necessário em certas ligações, mas não garante melhorar a conversão. O resultado depende de como o equipamento recupera ou gera seu relógio local. Há circuitos que acompanham a referência ao mesmo tempo que reduzem parte de suas variações; a documentação de uma implementação da RME mostra esse tipo de tratamento. Seus resultados não são números universais para outros projetos. [R3](#r3)

Um clock serve para organizar a amostragem. Ele também não é o mesmo comando usado para indicar andamento musical. Marcar 120 BPM por MIDI e manter conversores sincronizados são tarefas diferentes, ainda que ambas envolvam tempo.

## Para quem quer ir mais fundo

A diferença hipotética de uma amostra por segundo em 48.000 corresponde a aproximadamente 20,83 partes por milhão: `1/48000 × 1.000.000`. Em um minuto, sessenta amostras equivalem a 1,25 ms nessa taxa. Isso calcula a diferença acumulada entre as contagens, não prevê quando um aparelho real vai estalar.

Algumas arquiteturas aceitam fontes independentes usando conversão assíncrona de taxa. Elas recalculam uma sequência para acompanhar outro domínio de tempo, em vez de exigir que as duas fontes tenham osciladores fisicamente sincronizados. Essa função precisa existir no percurso; não é consequência automática de escolher o mesmo número no menu. [R4](#r4)

Acompanhar uma referência pode envolver correções contínuas. Uma **PLL** compara o oscilador local com essa referência e o ajusta para segui-la. A maneira de corrigir importa: o circuito pode acompanhar certas mudanças e atenuar outras variações. Saber que há uma PLL é um começo; seu comportamento depende de como o controle foi projetado. [R3](#r3)

## Próximos conteúdos

[Anterior: 16, 24 ou 32 bits?](../BTS-008/article.md) · [Próximo: como medir a qualidade de uma interface?](../BTS-010/article.md) · [Temporada 1](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Focusrite. [Understanding Clocking](https://support.focusrite.com/hc/en-gb/articles/25754947671314-Understanding-Clocking). Referência comum, líder e seguidores, word clock e recuperação por conexões digitais. Não se propõe uma fiação universal.

### R2

Walt Kester / Analog Devices. [MT-007: Aperture Time, Aperture Jitter, Aperture Delay Time](https://www.analog.com/media/en/training-seminars/tutorials/MT-007.pdf). Erro de tempo na amostragem e relação com a variação da tensão. Jitter de conversão não é tratado como sinônimo de escalonamento de software.

### R3

RME. [SteadyClock — Theory and Operation](https://archiv.rme-audio.de/en/support/techinfo/steadyclock.php). Exemplo de recuperação de clock e tratamento de jitter. Não se generalizam os resultados ou as alegações comerciais da implementação.

### R4

Analog Devices. [AD1896 — Asynchronous Sample Rate Converter](https://www.analog.com/en/products/ad1896.html). Exemplo de conversão assíncrona entre domínios de amostragem. Não se transferem taxas, limites ou desempenho desse componente para qualquer interface.
