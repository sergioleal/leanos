# USB Audio Class

> O que permite ao sistema reconhecer uma interface de áudio sem um driver exclusivo do fabricante?

<!-- BTS-012; Behind the Sound; Temporada 2; versão 0.1; 2026-12-08;
estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha e histórico em publication.md. -->

Você conecta uma interface a outro computador e ela aparece como entrada e saída de áudio, mesmo sem instalar o programa do fabricante. Isso pode funcionar porque equipamento e sistema conhecem um conjunto comum de regras para descrever e operar funções de áudio USB.

Essas regras formam a **USB Audio Class**, ou UAC. O driver de classe do sistema consegue atender dispositivos compatíveis porque não precisa descobrir do zero o significado de cada função.

## O dispositivo precisa dizer o que oferece

Ao ser reconhecido, o dispositivo fornece descrições estruturadas de suas capacidades: funções, canais, formatos, conexões lógicas e controles. São os **descritores**. O sistema usa essas informações para descobrir quais operações estão disponíveis e como preparar os fluxos.

Uma escolha de taxa ou formato precisa corresponder ao que o equipamento oferece e ao que o driver entende. Uma capacidade existir na especificação da classe não obriga toda interface a implementá-la. Da mesma forma, um painel do fabricante pode apresentar recursos que não ficam disponíveis por todos os caminhos de acesso. [R1](#r1)

```mermaid
flowchart TD
    E["Funções reais do equipamento"] --> D["Descritores de capacidades"]
    D --> S["Driver e serviços compatíveis"]
    S --> C["Configuração aceita"]
    C --> F["Fluxo de áudio"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** a descrição ajuda a preparar a comunicação. O fluxo só funciona numa configuração suportada pelos participantes; o desenho não garante que todo controle ou formato possível da classe exista no dispositivo.

“Funciona sem instalar driver” costuma significar que o sistema já dispõe de um driver adequado. Esse software continua existindo. No Windows, por exemplo, a documentação descreve um driver de classe USB Audio 2.0 incluído no sistema e a relação com drivers específicos de fabricantes. Isso não promete suporte idêntico a todas as versões de classe, controles e produtos. [R2](#r2)

## O que muda entre 1.0, 2.0 e 3.0?

A versão 1.0 já descreve funções de áudio por conexões lógicas e blocos de controle. O sistema pode reconhecer uma entrada, uma saída e capacidades declaradas segundo essa organização. Não é uma marca de qualidade sonora: descreve uma forma de comunicação. [R3](#r3)

Na versão 2.0, as fontes de clock ganham descrições próprias. Pense numa interface que pode seguir seu relógio interno ou o de uma entrada digital: além de pedir 48 kHz, o sistema pode precisar conhecer e selecionar a referência usada. A especificação permite descrever essas fontes e suas relações. Essa organização é uma mudança na função de áudio, diferente de aumentar a velocidade do cabo. [R1](#r1)

A família 3.0 inclui definições e perfis para funções básicas, com regras de organização e gerenciamento de energia. Esses perfis procuram tornar determinados tipos de função mais previsíveis para uma implementação compatível. Não representam uma promessa de que qualquer equipamento 3.0 tenha mais canais, melhor conversão ou menor atraso que qualquer 2.0. [R4](#r4)

As versões 1.0, 2.0 e 3.0 ajudam a acompanhar essa evolução, mas não esgotam as revisões da classe. Para saber o que funciona no seu computador, ainda é preciso conferir o suporte do sistema e do equipamento.

## A classe e a velocidade USB são informações diferentes

UAC 2.0 e USB 2.0 não são dois nomes para a mesma coisa. Um identifica regras da função de áudio; o outro pertence à especificação do barramento. Também é necessário saber a velocidade em que a conexão realmente opera e as capacidades dos endpoints.

O mesmo cuidado vale para o conector. Um plugue USB-C não determina sozinho a versão da classe nem os formatos que a interface consegue oferecer. Há ainda a capacidade de alimentação e as funções de dados do cabo e da porta. Reconhecer o formato físico não resolve essas outras perguntas.

Quando uma interface funciona num sistema e não em outro, a investigação precisa considerar a classe e os formatos suportados, o driver usado e os recursos exigidos. Não basta comparar números de versão e concluir que o maior atende automaticamente a tudo.

## Para quem quer ir mais fundo

As especificações separam a descrição de funções e controles da transferência dos fluxos. Por exemplo, escolher um formato ou consultar um clock é uma operação diferente de entregar grupos de amostras durante a execução. Os endpoints e a organização do transporte foram apresentados em [BTS-011](../BTS-011/article.md).

A representação lógica pode conter terminais, unidades de função e relações entre elas. Esses termos ajudam o sistema a conhecer o caminho descrito pelo dispositivo; não garantem que cada bloco corresponda a um chip separado dentro dele. Nas entidades de clock de UAC 2.0, a descrição pode indicar fonte interna ou externa e controles disponíveis. [R1](#r1)

Um driver do fabricante pode oferecer uma API ou funções adicionais. Um driver de classe pode cobrir o uso básico necessário, ou encontrar limitações para aquele caso. Compatibilidade e desempenho precisam ser verificados na combinação real, como já foi discutido em [BTS-002](../../season-01/BTS-002/article.md). A versão da classe, por si só, não mede nenhum dos dois.

## Próximos conteúdos

[Anterior: Como funciona o áudio USB?](../BTS-011/article.md) · [Próximo: Como funciona o Thunderbolt?](../BTS-013/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Esquemas conceituais e exemplos calculados; sem medições próprias.

### R1

USB-IF. [USB Audio Devices Release 2.0, erratas e ECNs até setembro de 2026](https://usb.org/sites/default/files/Audio2_with_Errata_and_ECN_through_Sep_14_2026.pdf). Descritores, topologia e entidades de clock. A revisão consultada não transforma classe de áudio e velocidade de barramento na mesma especificação.

### R2

Microsoft. [USB Audio 2.0 drivers](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/usb-2-0-audio-drivers). Driver de classe incluído no sistema e relacionamento com implementações específicas. Não é matriz completa de compatibilidade de todos os sistemas.

### R3

USB-IF. [Device Class Definition for Audio Devices, Release 1.0](https://www.usb.org/sites/default/files/audio10.pdf). Especificação de 18 de março de 1998: funções, unidades, terminais e descritores.

### R4

IEC / USB-IF. [IEC 62680-1-6:2019 — USB Audio 3.0 device class definition basic functions, prévia](https://cdn.standards.iteh.ai/samples/102576/dceddfdc0b3e48879b48480be81b1805/IEC-62680-1-6-2019.pdf). Recorte público das funções básicas e domínios de alimentação. Não foi declarada leitura integral da norma nem suporte universal à classe 3.0.
