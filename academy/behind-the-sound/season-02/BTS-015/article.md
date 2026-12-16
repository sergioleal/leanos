# O que é I²S?

> Como conversor e processador trocam amostras dentro de um equipamento?

<!-- BTS-015; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Dentro de uma interface, o ADC já transformou a guitarra em valores digitais. Esses valores ainda precisam chegar a outro circuito, que os recebe, organiza ou processa. Esse pequeno trecho pode usar I²S, mesmo que a conexão da interface com o computador seja USB.

O áudio atravessa os dois trechos: primeiro, entre os circuitos; depois, até o computador. I²S e USB podem fazer parte do mesmo caminho, cada um cumprindo uma função.

## Dados e sinais que dizem como lê-los

Para o próximo circuito, a guitarra agora chega como uma sequência de bits. Ele precisa saber quando ler cada bit e como reunir os pedaços no valor certo. **I²S**, também escrito I2S, organiza essa conversa entre circuitos com três sinais básicos: dados e duas referências para interpretá-los. A especificação da NXP, originada no formato da Philips, descreve essa organização. [R1](#r1)

A linha de dados envia os bits em sequência. Um valor de amostra ocupa vários bits; o receptor precisa reuni-los na ordem certa para recuperar aquele número. O **relógio de bits**, chamado SCK ou frequentemente BCLK, indica o ritmo dessa transmissão.

Ainda falta separar esquerda e direita. No fluxo estéreo básico, o sinal **word select**, ou WS, muda de estado para distinguir a posição de cada canal. Junto do relógio de bits, ele ajuda o receptor a reunir os valores sem trocar as partes de lugar. Um ciclo completo dessa seleção acompanha um quadro de áudio, com a amostra da esquerda e a da direita.

```mermaid
flowchart TD
    K["Referências SCK e WS"] -. "tempo e seleção" .-> A["ADC transmissor"]
    K -. "tempo e seleção" .-> P["Processador receptor"]
    A --> D["SD: sequência dos bits"]
    D --> P
    P --> B["Amostras organizadas"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** exemplo de captura. A geração das referências pode estar no transmissor, no receptor ou em outra função do projeto; o bloco de clock não exige um terceiro chip. As setas tracejadas não transportam amostras. Na reprodução, outro transmissor envia os dados ao DAC.

## O espaço de uma amostra pode ser maior que seu conteúdo

Suponha uma ligação estéreo a 48 kHz com 32 posições de bit reservadas a cada canal. Cada quadro usa 64 posições: 32 para a esquerda e 32 para a direita. O relógio de bits precisa acompanhar `48000 × 2 × 32 = 3.072.000` posições por segundo, ou 3,072 MHz.

O espaço reservado pode ser maior que o valor que precisa caber nele, como um campo de formulário com mais casas do que o número escrito. Assim, uma amostra de 24 bits pode ocupar uma posição de canal de 32 bits. Os 3,072 MHz contam o ritmo dos bits transmitidos; a música continua com 48 mil quadros por segundo. São contagens de coisas diferentes.

O receptor precisa estar configurado de acordo com o transmissor. Se ele agrupar os bits na posição errada, pode interpretar outros números. Não basta que os fios tenham os mesmos nomes ou que os dois chips anunciem suporte a áudio digital.

## Quem fornece o clock?

A função que gera SCK e WS coordena a transferência. Ela não precisa ser a mesma que envia os dados: um ADC pode transmitir enquanto recebe referências geradas por outro circuito. A especificação apresenta configurações com diferentes participantes controlando o tempo. [R1](#r1)

Vários conversores também exigem um relógio principal, frequentemente chamado de MCLK, relacionado à sua operação interna. Isso depende do componente e da arquitetura. Não torna MCLK um quarto sinal obrigatório de toda ligação I²S básica. O datasheet do PCM1808 mostra um exemplo de referências e formatos que precisam combinar com o conversor escolhido. [R2](#r2)

## Para quem quer ir mais fundo

Saber onde começa um valor é tão importante quanto receber seus bits. No I²S básico, o bit mais significativo — o que tem maior peso no número — começa um período do relógio depois da mudança de WS. Num formato alinhado à esquerda, essa relação é outra. Se o receptor interpretar o começo no lugar errado, pode montar números diferentes a partir da mesma sequência. [R1](#r1)

No exemplo de 48 kHz, trocar posições de 32 por posições de 24 bits muda a contagem do relógio para 2,304 MHz, se transmissor e receptor suportarem esse arranjo. A conta descreve a hipótese de transmissão, não um requisito universal de todo chip.

I²S foi concebido para a comunicação de circuitos, não como uma especificação completa de rede ou cabo externo de estúdio. Em ligações expostas por fabricantes, também é necessário conhecer níveis elétricos, pinagem, integridade dos sinais e requisitos do projeto. Não existe um único conector externo universal definido só pelo nome I²S.

O pequeno trecho entre ADC e processador pode ser uma parte eficiente do equipamento. Ainda assim, o tempo total até os fones inclui conversão, armazenamento e processamento em outras partes. A existência de I²S na placa não torna esses tempos nulos.

## Próximos conteúdos

[Anterior: Como funciona o PCI Express?](../BTS-014/article.md) · [Próximo: ADAT, S/PDIF, AES3 e MADI](../BTS-016/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

NXP. [UM11732 — I2S bus specification, Rev. 3.0, 2022](https://www.nxp.com/docs/en/user-manual/UM11732.pdf). Três sinais, papéis de transmissor/receptor/controlador e posição dos bits em relação a WS. Os exemplos de relógio são cálculos para arranjos declarados.

### R2

Texas Instruments. [PCM1808 datasheet, Rev. B](https://www.ti.com/lit/ds/symlink/pcm1808.pdf). Referências de clock e formatos de dados de um ADC concreto. Seus requisitos não são apresentados como regra de todo I²S.
