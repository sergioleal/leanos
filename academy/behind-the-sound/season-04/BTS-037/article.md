# DSP dedicado × CPU × GPU × FPGA

> O mesmo efeito pode ser feito de maneiras diferentes — o que isso muda no rig?

<!-- BTS-037; Behind the Sound; Temporada 4; versão 0.1; 2026-12-09; estado Pronto para publicação direta; revisão autoral e técnica concluída. Ficha em publication.md. -->

Um reverb pode rodar num plugin, numa unidade de rack ou numa pedaleira. O nome do efeito continua parecido, mas o projeto pode distribuir o trabalho de outra forma. Para entender a diferença, vale olhar quem calcula, onde ficam os dados e como eles chegam à saída.

A sigla **DSP** aparece com dois sentidos próximos. Pode significar processamento digital de sinais, o trabalho de transformar amostras, ou um processador voltado a esse trabalho. Uma CPU comum também faz processamento digital de sinais; “tem DSP” ainda deixa aberta a pergunta sobre a arquitetura.

## Um programa flexível ou um caminho mais especializado

A CPU executa instruções e pode assumir muitas tarefas: efeitos, gravação, tela, arquivos e serviços do sistema. Essa flexibilidade facilita reunir funções num computador. O tempo de áudio precisa conviver com o restante da organização.

Um **DSP dedicado**, no sentido de processador, pode oferecer recursos pensados para operações recorrentes de sinais, como multiplicar valores e acumular resultados. O capítulo de Smith descreve essa especialização e sua relação com acesso a dados e instruções. [R1](#r1) É uma explicação de arquitetura, não uma prova de que qualquer DSP supera qualquer CPU atual.

Pense na diferença entre uma cozinha que prepara muitos tipos de prato e uma estação organizada para repetir um preparo específico. A especialização pode facilitar o trabalho previsto; ainda precisamos saber qual preparo foi pedido, quanto cabe e como o material circula.

## A GPU precisa receber um trabalho que aproveite sua organização

Uma GPU oferece muitos recursos para trabalho paralelo. Algoritmos com operações independentes podem aproveitar essa organização, desde que o software tenha sido preparado para ela.

O trabalho completo inclui preparar a execução, disponibilizar dados e obter o resultado no momento necessário. O guia CUDA destaca a importância de reduzir transferências entre host e dispositivo. [R2](#r2) Em arquiteturas com memória compartilhada, o movimento pode ter outra forma, mas coordenação e disponibilidade continuam relevantes.

Um efeito calcular rapidamente na GPU pode ser uma vantagem concreta. Para tocar por ele, porém, o caminho precisa caber no prazo junto das entregas. O número de operações anunciado não diz sozinho quanto demora um pequeno grupo de áudio.

```mermaid
flowchart TD
    T["Tarefa de áudio e prazo"] --> C["Execução em CPU"]
    T --> D["Execução em DSP dedicado"]
    T --> G["Execução em GPU"]
    T --> F["Implementação em FPGA"]
    C --> R["Resultado, entrega e limites do projeto"]
    D --> R
    G --> R
    F --> R
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** alternativas para investigar uma função. Não são partes obrigatórias de um equipamento nem uma escala do pior para o melhor.

## Na FPGA, o projeto organiza lógica configurável

Uma **FPGA** permite configurar blocos lógicos e suas conexões para realizar circuitos digitais. O trabalho pode ser organizado como estágios que recebem e entregam dados continuamente, com paralelismo definido pelo projeto.

O documento da família 7 Series mostra lógica configurável, memória e blocos dedicados de cálculo. [R3](#r3) Isso ajuda a entender o princípio, sem transformar uma família histórica em recomendação atual.

Ela também tem limites: quantidade de lógica, memória, interfaces, frequência e dependências do cálculo. Um algoritmo que precisa guardar um trecho antes de responder continua precisando dessa informação. Usar FPGA não apaga a necessidade de projetar e medir o caminho.

## Para quem quer ir mais fundo

Os nomes não formam quatro caixas totalmente separadas. Uma FPGA pode conter processadores e blocos DSP; uma CPU pode executar várias operações por instrução; uma GPU pode dividir o mesmo chip com a CPU.

Para comparar uma implementação, procure a fronteira da medida: só o cálculo, o acesso aos dados ou a entrada até a saída? Inclua configuração, canais, precisão, armazenamento e condições térmicas quando pertinentes. Um processador reservado ao áudio pode reduzir certas disputas sem garantir um atraso menor em todas as funções.

A pergunta musical permanece a mesma: esse projeto entrega os efeitos necessários, com a resposta e a continuidade exigidas? A arquitetura explica como tentar chegar lá; o resultado pertence à implementação observada.

## Próximos conteúdos

[Anterior: como utilizar múltiplos núcleos?](../BTS-036/article.md) · [Próximo: ARM × x86 no áudio profissional](../BTS-038/article.md) · [Temporada 4](../README.md)

## Referências

Consulta: **2026-12-09**. Comparação arquitetural; sem ranking, medição ou recomendação de produto.

### R1

Steven W. Smith. [The Scientist and Engineer’s Guide to DSP, capítulo 28](https://www.dspguide.com/CH28.PDF). Operações recorrentes e organização de processadores de sinais. Exemplos históricos, sem usar seus números como panorama de desempenho atual.

### R2

NVIDIA. [CUDA C++ Best Practices Guide — Data Transfer Between Host and Device](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html#data-transfer-between-host-and-device). Movimentação e organização do trabalho; taxas históricas do guia não foram usadas como benchmark de áudio.

### R3

AMD / Xilinx. [7 Series FPGAs Data Sheet: Overview, DS180 v2.6.1, 2020](https://docs.amd.com/api/khub/documents/2LByHkO~nSZXcei2D55fTg/content). Lógica configurável, memória e blocos DSP; exemplo de arquitetura.
