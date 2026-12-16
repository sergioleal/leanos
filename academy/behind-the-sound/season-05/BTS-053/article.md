# Cadeias seriais e paralelas

> Por que misturar uma cópia tratada pode mudar mais do que a quantidade de efeito?

<!-- BTS-053; Behind the Sound; Temporada 5; versão 0.1; 2026-12-09; estado Pronto para publicação direta. Ficha em publication.md. -->

Você deixa uma pista de bateria seguir limpa e manda uma cópia para um compressor que trabalha bastante. Ao devolver essa cópia à mistura, pode trazer o corpo e a sustentação sem entregar o controle de todo o ataque ao compressor. Esse é um uso de processamento paralelo.

Na cadeia serial, a saída de um efeito alimenta o seguinte. Na paralela, o sinal se divide em caminhos que depois podem ser somados. A diferença é musical antes de ser uma questão de quantos núcleos o computador tem.

## Quem recebe o quê

Uma distorção antes do delay modifica a nota que será repetida. Um delay antes da distorção entrega as repetições e a nota atual ao mesmo estágio não linear. Quando elas coincidem, podem influenciar juntas a saturação. Trocar a ordem mudou a entrada de cada efeito.

No paralelo, uma cópia pode passar pela distorção enquanto outra permanece limpa. Na soma, o sinal limpo não atravessou aquele estágio. Temos outra relação entre articulação, corpo e textura, mesmo usando os mesmos efeitos.

```mermaid
flowchart TD
    I["Entrada"] --> D["Caminho direto"]
    I --> P["Caminho processado"]
    D --> S["Somar os caminhos"]
    P --> S
    S --> O["Saída"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Roteamento conceitual:** as setas descrevem áudio. Não garantem que o host execute os caminhos ao mesmo tempo em núcleos diferentes.

## Duas cópias podem se reforçar ou se contrariar

Se duplicamos exatamente o mesmo sinal, com mesmo ganho e alinhamento, cada valor encontra outro igual. A amplitude dobra: aumento de aproximadamente 6,02 dB. Não se trata de uma regra de volume percebido para quaisquer duas pistas; as cópias idênticas são a condição do cálculo.

Agora atrase uma cópia em 1 ms, mantendo amplitudes iguais. Uma oscilação de 500 Hz completa um ciclo em 2 ms. Quando uma cópia está no lado positivo desse ciclo, a outra, meio ciclo atrás, está no lado negativo. Na soma ideal, elas se cancelam nessa frequência.

Em outras frequências, o encontro muda: há reforços e cancelamentos distribuídos pelo espectro. Essa sequência é o filtro pente que também aparece ao somar sinal direto e atrasado. [R1](#r1) O atraso curto pode alterar o timbre sem soar como uma repetição separada.

## Alinhar resolve qual problema?

Um plugin que introduz espera pode informar essa latência ao host. Quando o host oferece compensação adequada àquele roteamento, pode atrasar o caminho mais rápido para reencontrar o outro no ponto de soma. A compensação de latência é documentada, por exemplo, pelo Ardour. [R2](#r2)

Isso corrige uma diferença de chegada descrita por um atraso. Não desfaz toda mudança de fase de um filtro nem transforma novamente uma distorção em áudio limpo. Equalização, saturação e modulação podem fazer o sinal tratado diferir do direto de outras maneiras.

Inverter polaridade também não equivale a corrigir qualquer desalinhamento: essa operação troca o sinal de todos os valores, enquanto um atraso muda a relação conforme a frequência. A organização desses caminhos continua a discussão de [ordem e mistura dos efeitos](../../season-00/BTS-A06/article.md).

## Para quem quer ir mais fundo

Um caminho de controle lateral, como o bumbo comandando um compressor no baixo, não é necessariamente uma parcela de áudio somada à saída. A direção das setas precisa distinguir quem fornece material sonoro de quem controla uma decisão.

O grafo de áudio ainda impõe dependências de cálculo. Um efeito serial aguarda a saída do anterior; ramos independentes podem oferecer oportunidade de execução simultânea. O host precisa organizar essa execução, como explicado em [Múltiplos núcleos](../../season-04/BTS-036/article.md).

Antes de atribuir uma mudança de timbre ao caráter de um efeito, vale compreender o encontro dos caminhos: quais sinais chegaram, com quais níveis e relações temporais. A mistura faz parte do processamento que ouvimos.

## Próximos conteúdos

[Anterior: processamento multitaxa](../BTS-052/article.md) · [Próximo: latência dos plugins](../BTS-054/article.md) · [Temporada 5](../README.md)

## Referências

Consulta: **2026-12-09**. Soma e cancelamento calculados para sinais ideais; sem teste de roteamento ou plugin.

### R1

Julius O. Smith III. [Feedforward Comb Filters](https://www.dsprelated.com/freebooks/pasp/Feedforward_Comb_Filters.html). Soma do direto com uma cópia atrasada.

### R2

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Dependências e compensação no host.
