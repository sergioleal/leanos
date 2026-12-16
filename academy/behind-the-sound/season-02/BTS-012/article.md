# USB Audio Class

> Como o computador sabe o que fazer com uma interface que você acabou de conectar?

<!-- BTS-012; Behind the Sound; Temporada 2; versão 0.2; 2026-12-08;
revisão autoral do corpo e aprofundamento concluída; publicação direta autorizada. Ficha em publication.md. -->

Você chega a outro estúdio, conecta sua interface ao computador e ela aparece no programa de gravação. As entradas estão lá. A saída para os fones também. Ninguém precisou instalar nada naquele momento.

Para quem só quer gravar, essa é a melhor parte: ligar e seguir com a música. Mas o computador precisou descobrir o que havia na outra ponta do cabo. Uma interface, um teclado controlador e uma impressora podem usar USB; cada um precisa ser tratado de um jeito.

A interface consegue se apresentar de uma forma que o sistema já conhece. É isso que a **USB Audio Class**, ou UAC, torna possível: um conjunto de regras comuns para descrever e usar funções de áudio.

## A apresentação acontece antes da primeira nota

Ao conectar a interface, o sistema recebe informações sobre suas funções: que entradas e saídas existem, quais formatos de áudio ela aceita e que controles oferece. Essas descrições organizadas são chamadas de **descritores**. Pense nelas como a ficha técnica que o próprio equipamento entrega ao computador, com campos que o software sabe ler. [R1](#r1)

A comparação tem uma diferença importante em relação à ficha que você lê numa loja: aqui, os campos seguem uma organização definida para que o sistema possa preparar a comunicação. Não são frases de propaganda nem uma descrição livre de tudo o que o fabricante gostaria de anunciar.

O **driver de classe** já instalado no sistema conhece essa organização. Por isso, consegue preparar uma função compatível sem precisar de um driver exclusivo para cada modelo. “Não instalei driver” pode significar justamente que o necessário já estava ali. O Windows, por exemplo, inclui um driver de classe para USB Audio 2.0. [R2](#r2)

```mermaid
flowchart TD
    I["Interface conectada"] --> D["Informa funções e formatos"]
    D --> S["Driver entende a descrição"]
    S --> C["Sistema prepara uma configuração aceita"]
    C --> A["Entradas e saídas disponíveis ao programa"]
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** a comunicação começa pela descrição das capacidades. Uma função precisa ser oferecida pelo equipamento e compreendida pelo driver para entrar nesse caminho.

## Os dois números 2.0 respondem a perguntas diferentes

Volte à interface e ao teclado controlador ligados ao computador. Ambos usam uma ligação USB, mas um entrega áudio e o outro pode enviar mensagens sobre teclas e controles. Saber como os dados atravessam o cabo ainda não diz ao sistema como usar cada equipamento.

É essa separação que aparece nos nomes. **USB 2.0** pertence às regras da ligação. **USB Audio Class 2.0** pertence às regras da função de áudio: como ela se descreve e quais operações podem ser combinadas com o sistema. Os dois números iguais não tornam os dois documentos a mesma coisa.

Na prática, olhar apenas “USB 2.0” na embalagem não responde se a interface vai oferecer, naquele sistema, todos os canais e controles de que você precisa. Tampouco o encaixe USB-C resolve isso. Ele pode entrar na porta e ainda faltar suporte à função desejada, ao modo de conexão ou à alimentação exigida.

## O que mudou entre as versões da classe?

A UAC 1.0 já permite descrever caminhos e controles de áudio. Ela dá ao sistema uma organização comum para reconhecer funções compatíveis, em vez de tratar cada aparelho como um caso inteiramente desconhecido. [R3](#r3)

Na UAC 2.0, as fontes de clock ganham descrições próprias. Isso fica mais concreto numa interface com entrada digital: ela pode trabalhar com o relógio interno ou acompanhar uma referência externa. O sistema precisa saber quais escolhas existem e como consultá-las ou selecioná-las. A classe descreve essas relações; não é apenas uma promessa de que os bits correrão mais depressa pelo cabo. [R1](#r1)

A família 3.0 também inclui perfis para funções básicas e regras de gerenciamento de energia. A ideia de um perfil é definir de forma mais específica certas combinações de funções, para que implementações compatíveis saibam o que esperar umas das outras. [R4](#r4) Isso não permite concluir que qualquer equipamento 3.0 soa melhor ou responde antes de qualquer 2.0.

Essas três versões ajudam a acompanhar a evolução, sem esgotar todas as revisões da classe. Para a sua gravação, a pergunta continua concreta: o que este aparelho oferece e o que este sistema consegue usar?

## Para quem quer ir mais fundo

A descrição pode incluir terminais, unidades de função, controles e fontes de clock ligados entre si. É uma representação que o software interpreta. Um bloco descrito não precisa corresponder a um chip separado dentro da caixa; o importante é a função que o dispositivo apresenta.

Também é possível que a interface funcione pelo driver de classe, mas dependa do software do fabricante para um mixer, roteamento ou recurso adicional. Abrir duas entradas no programa e controlar todas as funções internas são exigências diferentes. A capacidade estar prevista na especificação não obriga cada produto a implementá-la.

Antes de uma sessão em outro computador, portanto, vale conferir a combinação que será usada: entradas, saídas, taxa e controles necessários, com o driver disponível. O funcionamento básico pode ser imediato; a lista completa de recursos depende do encontro entre equipamento e sistema.

## Próximos conteúdos

[Anterior: como funciona o áudio USB?](../BTS-011/article.md) · [Próximo: como funciona o Thunderbolt?](../BTS-013/article.md) · [Temporada 2](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo de conexão e comparação da ficha técnica são conceituais; sem teste de compatibilidade de produtos.

### R1

USB-IF. [USB Audio Devices Release 2.0, erratas e ECNs até setembro de 2026](https://usb.org/sites/default/files/Audio2_with_Errata_and_ECN_through_Sep_14_2026.pdf). Descritores, funções e entidades de clock. Não é a especificação do barramento USB.

### R2

Microsoft. [USB Audio 2.0 drivers](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/usb-2-0-audio-drivers). Driver de classe incluído no sistema e relação com drivers específicos; sem matriz universal de compatibilidade.

### R3

USB-IF. [Device Class Definition for Audio Devices, Release 1.0](https://www.usb.org/sites/default/files/audio10.pdf). Funções, terminais, unidades e controles.

### R4

IEC / USB-IF. [IEC 62680-1-6:2019 — USB Audio 3.0 basic functions, prévia pública](https://cdn.standards.iteh.ai/samples/102576/dceddfdc0b3e48879b48480be81b1805/IEC-62680-1-6-2019.pdf). Funções básicas e domínios de alimentação; consulta limitada à prévia, sem alegar leitura integral da norma.
