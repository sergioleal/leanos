# Como medir latência corretamente?

> Como acompanhar a ida e volta de um sinal sem confundir o tempo de viagem com a posição corrigida da gravação?

<!-- BTS-027; Behind the Sound; Temporada 3; versão 0.1; 2026-12-08; estado Pronto para publicação direta; revisão editorial e técnica concluída. Ficha em publication.md. -->

Uma palhetada tem um começo reconhecível, mas repetir a mesma palhetada não produz dois instantes de referência idênticos. Para medir um caminho de áudio, é mais útil enviar um sinal conhecido e observar quando ele volta.

O teste precisa começar por uma pergunta concreta. Queremos a ida e volta entre software, saída física e entrada física? A resposta acústica até um microfone? O atraso de um efeito inserido? Cada escolha inclui etapas diferentes.

## Um cabo fecha um caminho de teste

Num loopback elétrico, uma saída da interface é ligada a uma entrada compatível. O software envia o sinal pela reprodução e observa o retorno pela captura. A documentação de jack_iodelay descreve esse percurso e esclarece que entram os conversores presentes no caminho. [R1](#r1)

Use conexões e níveis adequados às portas: uma saída de linha para uma entrada compatível, conforme a documentação do equipamento. Saída de potência de amplificador não é saída de linha. O método aqui é uma explicação de medição; não exige desmontagem nem um ensaio novo para acompanhar a série.

```mermaid
flowchart TD
    S["Sinal de teste no software"] --> O["Reprodução e saída física"]
    O --> C["Cabo de loopback compatível"]
    C --> I["Entrada física e captura"]
    I --> R["Retorno observado pelo software"]
    S -. "referência conhecida" .-> M["Comparação temporal"]
    R --> M
    classDef default fill:#141416,stroke:#55C8E8,color:#F6F6F2;
    linkStyle default stroke:#55C8E8,stroke-width:2px;
```

**Esquema conceitual:** o ponto inicial é o sinal usado pelo software de teste; o final é o retorno observado. Não é uma medição isolada de ADC, DAC ou driver, nem inclui automaticamente alto-falante e ar.

Monitoração direta ou outro retorno pode criar caminhos paralelos e confundir o resultado. O roteamento precisa deixar claro qual sinal foi comparado. Evite realimentar a entrada novamente para a mesma saída de teste.

## Reconhecer o sinal que voltou

Um impulso curto oferece uma marca temporal simples, mas filtros podem espalhar sua energia por várias amostras. Escolher o primeiro valor diferente de zero e escolher o maior pico podem produzir resultados diferentes. Ruído também dificulta definir o começo.

Se você já arrastou uma gravação para fazer dois ataques coincidirem na tela, conhece a ideia de procurar um encaixe. O software pode fazer uma busca parecida: desloca numericamente uma sequência em relação à outra e compara seus valores. Ele não reconhece a frase musical; calcula em que posição os sinais se parecem mais. Esse procedimento é a **correlação cruzada**. A documentação do SciPy apresenta a conta e os índices de deslocamento. [R2](#r2)

Ela não resolve tudo automaticamente. Um tom periódico pode se parecer consigo mesmo a cada ciclo, produzindo vários candidatos. Distorção, ruído, inversão de polaridade ou filtros também exigem interpretar o sinal e o critério de pico. A ferramenta deve explicar o método que utiliza.

## O que precisa acompanhar o resultado

Registre equipamento, driver e versão, API, taxa, grupos aceitos, canais, roteamento, processamento e carga. Informe também como a compensação automática foi tratada. Se a DAW reposicionou o retorno, a distância vista na sessão pode mostrar apenas o que restou depois da correção. [R3](#r3)

Repita a observação em condições definidas e registre falhas, além dos valores válidos. Escolher apenas a tentativa mais curta esconderia instabilidade. Uma distribuição de medições será discutida em [BTS-028](../BTS-028/article.md).

## Para quem quer ir mais fundo

Se uma ferramenta encontra um deslocamento inteiro de 384 quadros num fluxo a 48 kHz, a conversão de unidade é `384/48000 = 0,008 s`, ou 8 ms. Esse exemplo é calculado, não uma medição feita pela Academy.

Uma amostra nessa taxa corresponde a aproximadamente 20,83 µs. Isso descreve a grade de uma busca em deslocamentos inteiros, não a exatidão garantida de qualquer instrumento. Algumas técnicas estimam deslocamentos fracionários; sua incerteza continua dependendo do sinal, do modelo e do equipamento.

A soma medida não permite dividir a ida e volta por dois para descobrir separadamente entrada e saída. Elas podem ser assimétricas. Também não permite identificar um atraso de sistema operacional por subtração de N/fs. Para isolar uma etapa, são necessárias outras fronteiras ou evidências.

Um resultado útil diz exatamente o que atravessou o cabo, como o retorno foi localizado e quais condições permaneceram iguais. Assim outra pessoa consegue avaliar o número sem precisar adivinhar o teste.

## Próximos conteúdos

[Anterior: latência reportada × latência real](../BTS-026/article.md) · [Próximo: o que é jitter temporal?](../BTS-028/article.md) · [Temporada 3](../README.md)

## Referências

Consulta: **2026-12-08**. Método explicado, sem executar teste de hardware ou produzir resultado experimental.

### R1

JACK. [jack_iodelay — manual distribuído pelo Arch Linux](https://man.archlinux.org/man/jack_iodelay.1.en). Portas de teste, loopback físico e conversores incluídos.

### R2

SciPy. [scipy.signal.correlate](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.correlate.html). Definição da correlação e interpretação dos deslocamentos. Não se prescreve uma versão de biblioteca ou implementação obrigatória.

### R3

Ardour. [Latency and Latency-Compensation](https://manual.ardour.org/synchronization/latency-and-latency-compensation/). Alinhamento que precisa ser conhecido ao interpretar uma gravação de retorno.
