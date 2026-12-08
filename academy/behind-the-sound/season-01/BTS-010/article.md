# Como medir a qualidade de uma interface?

> O que as medições revelam sobre uma interface e quais condições tornam a comparação válida?

<!-- BTS-010; Behind the Sound; Temporada 1; versão 0.1; 2026-12-08;
estado Revisão editorial e técnica concluída; publicação direta autorizada. Ficha e histórico em publication.md. -->

Uma ficha anuncia uma faixa dinâmica; outra destaca um valor de ruído; uma terceira coloca “24 bits” em letras grandes. Esses números não respondem necessariamente à mesma pergunta. Uma entrada pode ter bastante margem para sinais fortes e ainda exigir atenção ao ruído quando o microfone entrega pouco sinal.

Medir começa por escolher o caminho e a pergunta. A entrada de microfone, a entrada de linha e a saída de fones têm funções e condições diferentes. Não existe um único teste que transforme tudo isso numa nota completa de qualidade.

## O que acontece com um sinal conhecido?

Imagine enviar uma senoide conhecida a uma entrada adequada e observar a saída do caminho escolhido. Se o sistema fosse perfeitamente linear, ela continuaria com a mesma frequência, apenas com o ganho e o atraso correspondentes. No sistema real, também podemos encontrar ruído e novas frequências.

Uma análise de frequência permite separar a oscilação original de outras parcelas. Os harmônicos ficam em duas, três ou mais vezes a frequência de base, como vimos em [BTS-A02](../../season-00/BTS-A02/article.md). A **THD**, distorção harmônica total, compara uma combinação dessas parcelas harmônicas com a referência escolhida. Ela não conta automaticamente todo o ruído. [R1](#r1)

A **THD+N** inclui também o ruído na banda medida. Em uma medição por remoção do tom, retiramos a frequência de teste e analisamos o que resta. Esse restante depende tanto do aparelho quanto dos limites e das condições do teste. Uma banda mais larga pode incluir mais ruído; mudar o nível pode mudar a distorção. [R1](#r1)

```mermaid
flowchart TD
    G["Fonte analógica de teste"] --> I["Entrada e conversão em teste"]
    I --> A["Análise dos dados"]
    A --> F["Tom e resposta em frequência"]
    A --> R["Harmônicos e ruído residual"]
    C["Nível, ganho, banda e carga"] -. "condições" .-> I
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    classDef analogico fill:#141416,stroke:#FF5A00,color:#F6F6F2;
    class G analogico;
    linkStyle default stroke:#B8B8B4,stroke-width:2px;
    linkStyle 0 stroke:#FF5A00;
    linkStyle 1 stroke:#55C8E8;
```

**Esquema conceitual:** este recorte mostra uma entrada analógica e a análise após a conversão. Testar uma saída ou uma conexão digital exige outro recorte e instrumentação adequada. As condições fazem parte do resultado. O desenho não é uma instrução de conectar uma saída de potência à entrada da interface, nem representa um ensaio realizado pela Academy.

A **SINAD** expressa a relação entre o sinal e o conjunto de ruído e distorção, conforme a definição adotada. Em especificações usuais, uma SINAD maior indica menos residual em relação ao sinal. Já THD+N pode aparecer em porcentagem ou em decibels com uma relação inversa. É preciso ler a definição, não comparar números de sinais diferentes como se fossem a mesma escala. A documentação técnica alerta para variações de convenção. [R2](#r2)

## O ruído precisa de uma referência

A **SNR**, relação sinal-ruído, compara um sinal de referência ao ruído medido. A **faixa dinâmica** procura caracterizar a distância entre uma condição de nível alto e o limite inferior determinado pelo teste. Dependendo do método, pode envolver um sinal pequeno, ponderação e procedimentos específicos; não se deve substituir automaticamente um número pelo outro. [R1](#r1)

Na entrada de microfone, há ainda a pergunta: quanto do ruído observado vem do pré, depois de considerar seu ganho? O **EIN**, ruído equivalente de entrada, ajuda nessa comparação. Mas ganho, resistência da fonte, banda e ponderação precisam ser conhecidos. Dois números de EIN sem essas condições podem parecer comparáveis e não ser. O mecanismo foi explicado em [BTS-004](../BTS-004/article.md).

A ponderação dá pesos diferentes às frequências medidas. Uma especificação com ponderação A e outra sem ponderação não formam, só pelos valores, uma disputa justa. A resistência usada para representar a fonte também participa do ruído; medir uma entrada em curto não equivale a todas as condições de um microfone.

## A resposta também muda com frequência e carga

Uma medição com um tom em uma frequência não descreve toda a banda. A **resposta em frequência** mostra como o nível varia ao percorrer frequências, sob condições definidas. A faixa e a tolerância precisam aparecer juntas: escrever apenas “20 Hz a 20 kHz” não diz quão uniforme foi a resposta.

Na saída de fones, a carga conectada pode mudar o que o circuito consegue entregar. Potência, nível máximo e distorção precisam ser interpretados para aquela carga. Uma ficha real pode listar condições diferentes para entradas de microfone, instrumento, linha e saída de fones; a documentação da Scarlett 2i2 é um exemplo dessa separação, não uma classificação de marcas. [R3](#r3)

Se um teste envia a saída da interface de volta à sua entrada, o resultado reúne DAC, saída analógica, ligação, entrada e ADC. Um **loopback** é útil, mas não permite atribuir todo ruído ou distorção ao pré ou ao conversor de entrada isoladamente. O equipamento de medição também pode limitar o resultado.

## Para quem quer ir mais fundo

Num exemplo hipotético, um sinal de 1 V RMS e um residual combinado de 10 µV RMS dão uma relação residual/sinal de `0,00001`. Em porcentagem, são 0,001%; em decibels, `20 log10(0,00001) = −100 dB`. A relação sinal/residual é o inverso e dá +100 dB. Os sinais opostos vêm da escolha da razão, não de dois desempenhos físicos diferentes.

Para relacionar uma medição de THD+N a SINAD, é necessário conhecer a referência, a banda, os filtros e a definição de residual. Não converter qualquer número impresso apenas trocando seu sinal. THD sem ruído, THD+N e SINAD também não são nomes intercambiáveis. [R2](#r2)

Uma comparação reproduzível registra caminho, conexões, taxa, ganho, nível e frequência do teste, carga, banda, ponderação e instrumento usado. Se for um ensaio de estabilidade ou latência, precisa também do percurso e das condições computacionais pertinentes. Isso não foi medido neste artigo.

Ruído e distorção, capacidade de saída, latência e estabilidade descrevem aspectos diferentes. Uma interface pode ter bom desempenho numa medida e falhar na condição de uso necessária ao músico. A avaliação precisa manter visível qual pergunta cada resultado respondeu, sem transformar uma medição isolada numa promessa sobre toda gravação.

## Próximos conteúdos

[Anterior: o relógio do áudio digital](../BTS-009/article.md) · [Rever o fluxo de uma gravação](../BTS-001/article.md) · [Temporada 1](../README.md)

A [Temporada 2](../../season-02/README.md) começa com [Como funciona o áudio USB?](../../season-02/BTS-011/article.md).

## Referências

Consulta: **2026-12-08**. Diagramas conceituais e exemplos calculados; sem medições próprias.

### R1

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf). THD, THD+N, SNR, EIN, faixa dinâmica, banda e condições de teste. Não adotadas recomendações comerciais ou uma ponderação universal.

### R2

Walt Kester / Analog Devices. [MT-003: Understand SINAD, ENOB, SNR, THD, THD+N and SFDR](https://www.analog.com/media/en/training-seminars/tutorials/MT-003.pdf). Definições e relações sob condições iguais. Convenções de razão e banda precisam ser verificadas, especialmente ao comparar ADCs e especificações de áudio.

### R3

Focusrite. [Scarlett 2i2 4th Gen Specifications](https://userguides.focusrite.com/hc/en-gb/articles/19640392541202-Scarlett-2i2-4th-Gen-Specifications). Exemplo de especificações separadas por entrada e saída, com condições de ganho, nível, carga e ponderação. Sem ranking ou recomendação de compra.
