# De onde vêm o ruído, o hum e a microfonia?

> Por que hiss, zumbido e apito exigem explicações e ações diferentes?

<!-- BTS-A10; Behind the Sound; Temporada 0; versão 0.2; 2026-12-08;
estado Em revisão. Metadados e histórico em publication.md. -->

## Onde estamos no fluxo de áudio

Ao parar de tocar, você percebe um sopro contínuo. Em outra situação aparece um zumbido; em outra, um apito que cresce quando o microfone se aproxima da caixa. Chamar tudo isso de “ruído” é compreensível na conversa, mas insuficiente para localizar a causa.

O problema pode estar em diferentes pontos do [mapa mestre](../BTS-A01/article.md#figura-1--mapa-mestre-analógico). Vamos usar [níveis](../BTS-A04/article.md), [pedais](../BTS-A05/article.md) e [conexões](../BTS-A09/article.md) para separar mecanismos.

## Ouça a pista, depois procure o mecanismo

Quando uma banda para, um sopro, um zumbido e um apito crescente contam histórias diferentes. Em vez de imaginar um único defeito chamado ruído, separe o que permanece constante, o que acompanha os controles e o que muda de acordo com posição e conexões.

Para a microfonia, imagine um comentário que volta pelo sistema de som e é repetido novamente pelo microfone. Cada volta pode reforçá-lo até o limite do conjunto. A correspondência real é microfone → amplificação → alto-falante → retorno acústico. Esse modelo não explica hiss eletrônico ou todo zumbido.

Na prática, reduzir o ganho do caminho que está realimentando e observar o posicionamento é uma investigação diferente de procurar uma alimentação ruidosa. Não é preciso alterar aterramentos de proteção ou abrir equipamentos para fazer essa distinção inicial.

```mermaid
flowchart TD
    M["Microfone"] --> A["Mesa e amplificação"]
    A --> C["Alto-falante"]
    C -. "som que retorna à captação" .-> R["Microfone capta novamente"]
    classDef default fill:#141416,stroke:#B8B8B4,color:#F6F6F2;
    linkStyle 0,1 stroke:#FF5A00,stroke-width:2px;
```

**Esquema conceitual de realimentação acústica:** o último bloco é a nova passagem pelo mesmo microfone, não outro equipamento. O ciclo foi desenhado aberto para mostrar uma volta sem cruzar setas. Nem todo ruído vem desse ciclo. O diagrama não representa necessariamente uma falha presente em qualquer sistema.

## O que é e por que importa

| Sintoma | Mecanismo possível | O que o sintoma sozinho não prova |
| --- | --- | --- |
| Hiss, ou sopro | Ruído eletrônico de banda larga e sua amplificação. | Que a causa está no último equipamento da cadeia. |
| Hum ou buzz | Rede elétrica, indução, alimentação ou correntes em interconexões. | Que existe necessariamente um loop de terra. |
| Apito sustentado | Realimentação acústica ou outra oscilação. | Que todo microfone está defeituoso. |
| Estalo ou interrupção | Contato, comutação ou alimentação, entre outras causas. | Uma causa única sem verificar o percurso. |

Essa tabela organiza hipóteses. Identificar um padrão auditivo ajuda, mas não substitui evidência sobre sua origem.

## Como funciona

### Ruído eletrônico e relação sinal-ruído

Componentes e circuitos acrescentam ruído. Resistores têm ruído térmico; estágios ativos têm contribuições de tensão e corrente de ruído. Fonte, impedância e largura de banda participam do resultado. Um circuito de alto ganho pode tornar audível um ruído que antes parecia pequeno. [R1](#r1)

**Relação sinal-ruído**, ou SNR, compara um sinal de referência ao ruído medido em condições definidas. É necessário informar banda, ponderação e referência para comparar números. Aumentar ganho depois da captura amplifica tanto o sinal quanto o ruído já presentes; isso não melhora automaticamente a relação entre eles. [R2](#r2)

### Interferência, blindagem e aterramento

Campos elétricos, magnéticos e radiofrequência podem se acoplar ao circuito por mecanismos diferentes. Blindagem e geometria das conexões ajudam em situações específicas, mas nenhuma blindagem comum resolve indistintamente todas as frequências e formas de acoplamento.

Quando equipamentos possuem diferentes caminhos de referência e interconexão, correntes podem circular por trajetos que introduzem perturbação no áudio. Um **loop de terra** é uma possibilidade, não o diagnóstico automático de todo zumbido. Balanceamento, isolamento apropriado e projeto de blindagem tratam problemas diferentes. [R3](#r3)

### Realimentação acústica

O microfone capta parte do som reproduzido, que volta a ser amplificado. Dependendo do ganho e da fase do ciclo em uma frequência, a perturbação pode se sustentar e crescer até limites do sistema. A frequência que aparece depende do conjunto microfone, caixa, posicionamento e ambiente. [R4](#r4)

Instrumentos também podem fechar um percurso acústico: o som da caixa excita cordas ou partes do instrumento. Às vezes essa realimentação é desejada musicalmente; em outras situações, torna-se instável. É preciso distingui-la de uma oscilação puramente eletrônica.

## Exemplo prático: raciocínio de diagnóstico

Comece identificando o caminho ativo e use os controles normais do equipamento, com o nível de escuta reduzido. Faça uma mudança por vez e registre qual trecho foi alterado. Não desconecte a carga de um amplificador para “testar o silêncio”.

| Observação | Próxima pergunta útil |
| --- | --- |
| O zumbido varia com a posição do instrumento. | Há acoplamento ambiental no instrumento ou em seu entorno? |
| O problema surge ao acrescentar um pedal. | Mudaram a alimentação, as interconexões, o ganho ou a referência elétrica? |
| O apito muda com a posição do microfone. | Há retorno acústico e ganho suficiente para fechar o ciclo? |
| O ruído diminui ao reduzir o ganho inicial. | Que parte do ruído está sendo amplificada nesse ponto? |

Essas respostas restringem hipóteses; não constituem provas isoladas de defeito.

## Para quem quer ir mais fundo

A explicação prática acima pode ser lida por si só. Esta seção acrescenta a formalização e pode ser consultada depois.

### Calculando a relação sinal-ruído

Em um exemplo numérico ideal, 1 V RMS de sinal e 1 mV RMS de ruído, medidos na mesma banda, dão `20 log10(1/0,001) = 60 dB` de SNR. Multiplicar ambos por dez mantém 60 dB, se nenhum novo ruído ou limite for acrescentado.

## Mitos e equívocos comuns

**“Ground lift é retirar o terra da tomada.”** O comando de áudio de um dispositivo apropriado não autoriza eliminar o condutor de proteção da alimentação. Nunca remova essa proteção ou proponha adaptadores para anulá-la. [R3](#r3)

**“Um gate resolve a causa do ruído.”** Ele pode reduzir a passagem quando o sinal fica abaixo do limiar. O ruído pode continuar durante as notas, e o mecanismo que o produz permanece.

## O que aprendemos

Hiss, hum, interferência e realimentação não são uma única falha. Localize o trecho do fluxo, observe condições e trate a hipótese sustentada pelos fatos. Segurança elétrica e estabilidade fazem parte da conexão correta, não de uma preferência sonora.

## Próximos conteúdos

[Anterior: microfones e DI](../BTS-A09/article.md) · [Próximo: latência analógica](../BTS-A11/article.md) · [Temporada 0](../README.md)

## Referências

Consulta: **2026-12-08**. Exemplo de SNR calculado; tabela de sintomas apresenta hipóteses, não resultados de diagnóstico medidos.

### R1

Analog Devices. [AN-940: Low Noise Amplifier Selection Guide for Optimal Noise Performance](https://www.analog.com/en/resources/app-notes/an-940.html), ruído térmico, tensão/corrente de ruído e banda.

### R2

Dennis Bohn / Rane. [Audio Specifications](https://www.ranecommercial.com/legacy/pdf/ranenotes/Audio_Specifications.pdf), seção “S/N or SNR”. Referência, largura de banda e ponderação nas especificações.

### R3

Rane Technical Staff. [Sound System Interconnection](https://www.ranecommercial.com/legacy/note110.html), referências de sinal, loops, blindagem e preservação dos meios de aterramento de proteção. Não executar alterações internas com base neste artigo.

### R4

Gino Sigismondi / Shure. [Introduction to Recording and Sound Reinforcement](https://content-files.shure.com/Pubs/recording-and-sound-reinforcement/us_pro_al1568_recordingsound.pdf), seções de realimentação e ganho acústico. Fundamenta o ciclo microfone–amplificação–caixa–ambiente.
