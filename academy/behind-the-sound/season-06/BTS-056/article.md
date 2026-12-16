# USB realmente tem mais latência que Thunderbolt?

> O que uma comparação de duas interfaces revela sobre o conector?

<!-- BTS-056; Behind the Sound; Temporada 6; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Você toca a mesma guitarra em dois rigs e um parece responder antes. Um usa USB; o outro, Thunderbolt. A diferença pode ser real, mas trocaram-se também interface, driver, conversores e talvez o buffer. O conector foi apenas uma das mudanças.

É como comparar duas gravações em salas diferentes e atribuir toda a diferença ao microfone. Para descobrir o que cada escolha fez, precisamos saber o que permaneceu igual.

## Duas comparações que respondem a perguntas diferentes

Comparar os dois rigs completos ajuda a escolher condições de trabalho para aquela sessão: qual sustenta os efeitos desejados com uma resposta adequada e sem falhas? Isso continua sendo útil mesmo quando os equipamentos são diferentes.

Já investigar a contribuição do transporte exige controlar mais coisas. Uma interface que oferece USB e Thunderbolt permite manter boa parte do caminho analógico e trocar a ligação com o computador. Ainda assim, os drivers e seus modos de operação mudam. O resultado pertence a essas duas implementações, não a todos os equipamentos com os mesmos conectores.

A organização dos buffers depende da API e da implementação; tamanhos pedidos pelo programa podem exigir adaptações no caminho real. A documentação de PortAudio desenvolve essas diferenças. [R1](#r1)

```mermaid
flowchart TD
    S["Mesma pergunta e caminho de áudio"] --> A["Condição USB documentada"]
    S --> B["Condição Thunderbolt documentada"]
    A --> C["Comparar ida e volta e falhas"]
    B --> C
    C --> L["Conclusão limitada às condições"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Desenho de comparação:** não é um resultado experimental nem uma afirmação de igualdade entre os caminhos.

## O mesmo buffer pode ser uma comparação injusta

Usar o mesmo número de amostras e a mesma taxa é um começo, mas não iguala automaticamente toda a espera. Margens adicionais e organização de entrada e saída podem diferir. O [buffer ao redor do buffer](../../season-03/BTS-023/article.md) continua existindo.

Outra pergunta é qual o menor ajuste estável de cada configuração sob a mesma carga. Um caminho pode aceitar um número menor no painel e falhar durante a música; outro pode terminar a sessão com mais margem. Precisamos registrar tanto o atraso quanto as falhas e a duração da observação.

Ida e volta medida por ligação física também precisa ficar separada do valor mostrado pelo host. A metade do total não revela automaticamente a entrada e a saída separadas: os dois lados podem ser assimétricos.

## Como ler um resultado publicado

Na avaliação da Fireface UFX+, Maxim Liadov relata aproximadamente 1 ms a mais de ida e volta em USB 3.0 que em Thunderbolt. O texto descreve uso de um desktop Core i7 a 4 GHz, 16 GB e placas com Thunderbolt 2 em Windows 7 x64 e Windows 10 Pro. [R2](#r2)

Esse é um relato sobre um equipamento e condições históricas. A passagem textual com a diferença não explicita, sozinha, todos os pares de taxa, buffer, versões e o procedimento de medição física. Por isso, ela serve como exemplo de comparação publicada, sem sustentar um ranking universal ou uma reprodução exata do ensaio. Os números do diagnóstico ASIO mostrado na página também não devem ser rebatizados como medições físicas independentes.

## Para quem quer ir mais fundo

Uma comparação mais informativa reúne várias observações por condição, conserva as falhas e alterna a ordem dos testes para reduzir a influência de mudanças de estado do computador. Intercalar repetições é uma técnica usada também em ferramentas de benchmark para lidar com variações do sistema. [R3](#r3)

Se o resultado mudar ao trocar só o driver, teremos evidência de que “USB” ou “Thunderbolt” estava descrevendo pouco do problema.

## Próximos conteúdos

[Anterior: testar uma interface](../BTS-055/article.md) · [Próximo: processamento a 192 kHz](../BTS-057/article.md) · [Temporada 6](../README.md)

## Referências

Consulta: **2026-12-09**. Nenhuma comparação própria foi executada; resultado externo e lacunas de método identificados no texto.

### R1

PortAudio. [Buffering, Latency and Timing Implementation Guidelines](https://github.com/PortAudio/portaudio/wiki/BufferingLatencyAndTimingImplementationGuidelines). Documento em desenvolvimento; diferenças de APIs e adaptação de buffers.

### R2

Maxim Liadov / ProSound iXBT. [RME Fireface UFX+: professional rack USB 3.0 and Thunderbolt interface](https://prosound.ixbt.com/en/interfaces/rme-ufx-plus.shtml). Relato externo, diagnóstico ASIO e condições históricas descritas pelo autor; não é recomendação de compra.

### R3

Google Benchmark. [User Guide](https://google.github.io/benchmark/user_guide.html). Intercalação de repetições e registro de condições, sem executar a ferramenta.
