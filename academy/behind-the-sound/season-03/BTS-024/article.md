# Por que o mesmo buffer gera latências diferentes?

> Se duas interfaces estão em 128 amostras, por que uma pode responder antes da outra?

<!-- BTS-024; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você leva o mesmo computador a um ensaio e liga outra interface. Abre o projeto de guitarra, mantém 48 kHz e escolhe as mesmas 128 amostras de antes. Parece que tudo o que importa ficou igual. Mas a resposta ao tocar pode mudar: o número copiado do painel não copiou o resto do equipamento.

O grupo continua cobrindo cerca de 2,67 ms. A diferença pode estar no caminho que as amostras percorrem antes e depois dele.

O número igual descreve uma condição igual apenas se as duas opções tiverem o mesmo significado. Ainda que descrevam o mesmo tamanho de trabalho, elas não tornam iguais conversores, transporte, armazenamento e driver.

## O grupo é conhecido; o restante precisa ser conhecido também

Uma implementação pode entregar ao aplicativo grupos diferentes dos que usa para conversar com o dispositivo. Outra pode manter uma quantidade adicional de dados pronta para a saída. Os mecanismos de adaptação entre tamanhos de grupos aparecem nas diretrizes de implementação do PortAudio. [R1](#r1)

A interface também tem sua organização interna. O caminho até o programa não termina no momento em que o ADC produziu uma amostra, e a saída não começa a soar no instante em que o programa terminou suas contas. O [artigo anterior](../BTS-023/article.md) localizou essas funções.

```mermaid
flowchart TD
    N["Mesma opção: 128 quadros a 48 kHz"] --> A["Conversão, filas e entrega da implementação A"]
    N --> B["Conversão, filas e entrega da implementação B"]
    A --> RA["Resposta completa do caminho A"]
    B --> RB["Resposta completa do caminho B"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** duas configurações comparadas, não dois ramos de áudio tocando juntos. O desenho não atribui um resultado melhor a uma marca ou transporte.

## Uma diferença que a conta do bloco não alcança

Para enxergar a diferença, vamos montar dois caminhos de exemplo. Ambos têm duas esperas consecutivas, cada uma cobrindo 128 quadros a 48 kHz: cerca de 5,33 ms ao todo. Depois de separar essas esperas, imagine que o restante do caminho leve mais 1 ms em A e mais 3 ms em B, sem sobreposição com os trechos já contados.

O resultado seria cerca de 6,33 ms em A e 8,33 ms em B. Não há contradição com o mesmo tamanho de grupo. As parcelas que não eram descritas por aquele tamanho eram diferentes.

Esses valores não vêm de interfaces medidas, e dois grupos não são uma regra universal de ida e volta. A conta só funciona porque o modelo declarou suas parcelas e evitou contá-las duas vezes. Num equipamento real, é necessário descobrir quais delas existem e quais já estão incluídas nas informações fornecidas.

## USB e Thunderbolt não são resultados prontos

USB organiza serviço aos endpoints; Thunderbolt pode levar PCIe por uma ligação externa. São diferenças de arquitetura que podem mudar transferências e esperas. Elas não especificam, sozinhas, o tempo dos conversores, as escolhas do driver ou o comportamento de um plugin. A [comparação dos transportes](../../season-02/BTS-018/article.md) acompanha essas posições.

A documentação de áudio de sistemas descreve múltiplas fontes de latência, enquanto a API do JACK considera os caminhos ligados a cada porta. [R2](#r2) [R3](#r3) Por isso, uma vantagem observada numa interface não se estende automaticamente a toda a família de conexão.

## O que manter igual na comparação

Use o mesmo começo e fim: entrada analógica até saída analógica, por exemplo, passando pelo mesmo processamento. Monitoração direta em um teste e retorno pelos plugins no outro não observam o mesmo caminho.

Mantenha taxa, quantidade de canais, formato, efeitos, modo do driver e carga definidos. Registre também se a configuração realmente se manteve ativa: o valor solicitado pode não ser o valor aceito. Compare a continuidade da execução, além do menor número disponível no painel.

Se ambos os caminhos forem estáveis e um apresentar menos atraso nas mesmas condições, esse é um resultado útil sobre aqueles conjuntos. Para explicar a causa, será preciso observar mais do que os dois valores finais.

## Para quem quer ir mais fundo

A diferença entre uma medida completa e o tempo nominal do grupo é um residual: tudo o que a subtração deixou de fora. Não é uma medida isolada do driver, do USB ou do sistema operacional.

Para atribuir uma parte a um componente, é preciso isolar seu efeito ou usar informação documentada que identifique aquela fronteira. Aumentar N e observar como a medida muda pode revelar uma relação, mas não torna toda parcela constante um “buffer oculto”. Filtros, entrega ao hardware e o próprio método de medição também precisam ser considerados.

## Próximos conteúdos

[Anterior: o que existe ao redor do buffer?](../BTS-023/article.md) · [Próximo: frequências maiores reduzem a latência?](../BTS-025/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Modelos numéricos hipotéticos, sem ranking ou medição de interfaces.

### R1

PortAudio. [Buffering, Latency and Timing Implementation Guidelines](https://github.com/PortAudio/portaudio/wiki/BufferingLatencyAndTimingImplementationGuidelines). Rascunho de implementação; adaptação entre grupos e dependência do host. Não usado como tabela atual de desempenho.

### R2

Microsoft. [Low Latency Audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio). Fontes de latência ao longo de captura, processamento e reprodução.

### R3

JACK. [Managing and determining latency](https://jackaudio.org/api/group__LatencyFunctions.html). Latência associada a caminhos e sentidos, não apenas ao tamanho nominal de grupo.
