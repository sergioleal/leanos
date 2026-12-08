# ADAT, S/PDIF, AES3 e MADI

> O que precisa combinar para levar canais digitais de um aparelho a outro?

<!-- BTS-016; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Um pré-amplificador externo oferece oito entradas e uma saída óptica. A interface também tem uma porta óptica. Você liga as duas, mas os oito canais não aparecem. O conector encaixa, mas isso ainda não diz ao receptor qual formato de áudio vai receber.

O problema pode estar antes da DAW. Para a conversa funcionar, as duas pontas precisam combinar o formato e a taxa e trabalhar com uma referência de tempo adequada. A porta que encaixa foi só a primeira condição.

## A mesma porta óptica pode ter outra função

Uma porta óptica do tipo TOSLINK pode ser usada para ADAT ou S/PDIF, conforme o equipamento. Esses nomes indicam formatos distintos, mesmo quando o conector parece igual. Há interfaces que permitem selecionar qual deles a porta vai receber ou transmitir. O manual da Digiface USB oferece um exemplo dessa escolha. [R1](#r1)

Em ADAT óptico básico, uma ligação pode levar oito canais a 44,1 ou 48 kHz. Agora você muda para 96 kHz e cada canal passa a gerar o dobro de amostras por segundo. Nos modos S/MUX, posições antes usadas por canais separados são reunidas para carregar esses dados adicionais: ficam quatro canais a 88,2/96 kHz. Com suporte a S/MUX4, ficam dois a 176,4/192 kHz. Transmissor e receptor precisam oferecer o modo escolhido. [R1](#r1)

Se a bateria usava as oito entradas, essa mudança aparece de forma bem concreta: alguns microfones deixam de caber no mesmo enlace. O cabo não precisa ter piorado; o espaço passou a atender mais dados por canal. Manter os oito pode exigir mais ligações ou uma combinação que aquele equipamento não oferece.

```mermaid
flowchart TD
    A["Pré e conversão externos"] --> T["Formato digital escolhido"]
    T --> C["Ligação compatível"]
    C --> R["Receptor no mesmo formato e taxa"]
    R --> M["Canais disponíveis ao sistema"]
    K["Referência de clock definida"] -. "sincronização" .-> A
    K -. "sincronização" .-> R
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o relógio pode ser recuperado da ligação ou chegar por outro caminho previsto. O bloco representa a referência escolhida, que pode estar num dos aparelhos. Não são três dispositivos ou dois cabos de clock obrigatórios.

## Dois canais também podem ser uma escolha completa

S/PDIF é muito usado para transportar dois canais PCM por uma conexão elétrica ou óptica compatível. Uma entrada S/PDIF pode, por exemplo, receber a saída estéreo digital de outro equipamento. Ela não se torna uma entrada ADAT de oito canais por usar luz no mesmo tipo de plugue.

**AES3**, frequentemente chamado de AES/EBU em equipamentos de estúdio, também organiza dois canais no uso PCM convencional. As implementações profissionais e as de S/PDIF diferem em aspectos elétricos e informações do fluxo. O manual do ADI-642 descreve essas diferenças e a compatibilidade oferecida por seu receptor específico. [R2](#r2)

Por isso, um adaptador de formato físico não prova que o destino aceite os níveis, a codificação e o conteúdo recebidos. Um XLR com áudio digital também não é uma saída analógica de microfone. A função da conexão precisa ser identificada antes de ligá-la a outra entrada.

## Quando há muitos canais: MADI

MADI, associado ao padrão AES10, foi desenvolvido para transportar muitos canais digitais por uma ligação. Existem modos de 56 e 64 canais em taxas de base, além de modos que usam mais capacidade para taxas maiores. Um sistema pode oferecer, por exemplo, 64 canais a 48 kHz e 32 a 96 kHz, conforme o modo e a implementação. [R2](#r2)

O transporte pode usar ligação coaxial ou óptica compatível com os equipamentos. Uma saída óptica MADI não deve ser tratada como ADAT apenas porque as duas usam luz. Elas precisam de transmissores, receptores e formatos apropriados.

Em um palco, MADI pode reunir muitas entradas de um conversor remoto antes de chegar ao sistema de gravação. A ligação reduz a quantidade de caminhos físicos de áudio, mas ainda exige decidir que canal corresponde a cada fonte e qual aparelho fornece a referência de tempo.

## O clock continua fazendo parte da conexão

Dois aparelhos ajustados para a mesma taxa nominal ainda podem ter relógios independentes. Nas ligações síncronas consideradas, o receptor precisa acompanhar a referência correta ou receber um sinal já adaptado por uma função apropriada. Os dados carregarem uma referência recuperável não significa que o aparelho a esteja usando na configuração atual. [R3](#r3)

É possível, então, o aparelho reconhecer que algo chegou e ainda não estar seguindo a referência certa. Procure o significado dos indicadores de presença e sincronização no manual: encontrar o fluxo e acompanhar seu tempo são partes diferentes do encontro.

## Para quem quer ir mais fundo

A comparação abaixo resume funções comuns, não todos os modos existentes:

| Formato | Exemplo de organização PCM | O que conferir |
| --- | --- | --- |
| ADAT óptico | Oito canais por ligação em 44,1/48 kHz. | Redução de canais por S/MUX, taxas aceitas e número de portas. |
| S/PDIF | Dois canais em um fluxo. | Meio elétrico ou óptico, conteúdo aceito, taxa e clock. |
| AES3 | Dois canais em um fluxo convencional. | Implementação elétrica, conteúdo e compatibilidade do receptor. |
| MADI | Muitos canais, com modos de 56/64 na faixa de base. | Modo de canais, taxa, organização do fluxo e conexão física. |

A tabela não inclui todos os usos não PCM, extensões ou variantes de conexão. Um conversor de formato pode resolver diferenças específicas; ele precisa declarar o que recebe e o que entrega. Não é a mesma coisa que apenas mudar a ponta do cabo.

Nesse arranjo, quem transformou os microfones em números foi o conversor do equipamento externo. A interface pode receber os canais já digitais e apresentá-los ao computador. A gravação ganhou entradas sem necessariamente usar seus ADCs locais; ao interpretar ruído ou latência, é esse caminho completo que precisa ser seguido.

## Próximos conteúdos

[Anterior: O que é I²S?](../BTS-015/article.md) · [Próximo: Áudio sobre Ethernet](../BTS-017/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

RME. [Digiface USB User’s Guide](https://rme-audio.de/downloads/dface_usb_e.pdf). Portas ópticas, ADAT, S/PDIF e canais em S/MUX e S/MUX4. Os valores por ligação foram derivados da organização de quatro portas do exemplo; suporte não é presumido em outros produtos.

### R2

RME. [ADI-642 User’s Guide](https://rme-audio.de/downloads/adi642_e.pdf). AES/EBU, S/PDIF, MADI, formatos de 56/64 canais e mudanças com taxa. Manual usado como exemplo técnico, sem adotar alegações comerciais de qualidade.

### R3

Focusrite. [Understanding Clocking](https://support.focusrite.com/hc/en-gb/articles/25754947671314-Understanding-Clocking). Referência comum, recuperação de clock por ligações digitais e word clock. Não se prescreve uma topologia universal.
