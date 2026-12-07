# Auditoria da instrumentação do round trip (P1 da diretriz do usuário, gestora 2026-12-07 11:40)

**Latency First.** Este documento sai só da LEITURA DO CÓDIGO (kernel `src/drivers/traco.rs`, `src/drivers/xhci.rs`; rig
`user/src/bin/rig.rs`, traço T0–T10) e dos números já publicados em `docs/TAXAS_CONSOLIDADO.md`. Nada aqui é medida nova.

**Vocabulário.** Daqui em diante não se diz "dentro/fora do Pi", e sim:
- **trecho instrumentado** = entre duas marcas do traço;
- **residual não localizado** = round trip − trecho instrumentado. O residual pode incluir xHCI, DMA e driver ainda não observados, além da interface e dos conversores.

## 1. O que cada marca é de fato

| Marca | Onde | O que registra | O que NÃO registra |
|---|---|---|---|
| T0 | — | não existe (fim da transferência IN no barramento) | — |
| T1 | `xhci.rs on_cap`, thread de áudio (núcleo 3, laço ocupado) | instante em que a thread de áudio TRATOU o evento de conclusão do pacote IN; MFINDEX lido nesse instante | quando o pacote passou no barramento nem quando o xHCI escreveu o evento. T1 − T0 = escrita do evento pelo xHCI + espera da volta do laço: não observado |
| T2 | syscall de leitura da captura (app) | o app leu os quadros (MFINDEX não lido: 0) | — |
| T3–T7 | rig (espaço de usuário) | início do bloco, cadeia, saída pronta, chamada de escrita | — |
| T7e | syscall de escrita (fim) | quadros aceitos na fila PCM | — |
| T8 | `xhci.rs fill_late` | o quadro foi posto num pacote OUT JÁ ENTREGUE ao controlador (modo tardio); MFINDEX; nº do pacote `s` | se o xHCI já tinha lido aquele buffer (pré-busca do isócrono, IST). Não observável aqui |
| T9 | — | não existe (pacote OUT servido no barramento) | — |
| T10 | `xhci.rs on_event` (saída) | instante em que a thread TRATOU o evento de conclusão que fez `done` passar de `s`; MFINDEX | quando o pacote saiu no barramento. T10 − T9 ≥ o resto do microquadro de serviço + escrita do evento + volta do laço |

- **Relógio:** CNTPCT_EL0 a 54 MHz no Pi (18,5 ns), o mesmo do kernel e do `ticks()` do rig.
  - **Resolução nas saídas:** o rig converte para µs inteiros (`r()` trunca), então cada intervalo publicado tem ±1 µs.
  - MFINDEX: 14 bits, 1 unidade = 1 microquadro de 125 µs (volta a cada 2,048 s); o rig desenrola.
- **Mesmas amostras:** SIM, no trecho T1..T10.
  - O rig casa cada bloco pelo ÍNDICE ACUMULADO do 1.º quadro do bloco: o pacote IN que o trouxe (contador CAP_WR), a leitura (CAP_RD), a escrita (PCM_IN_TOT), o FILL que o pôs no pacote `s` (PCM_OUT_TOT) e o 1.º evento OUT com `done > s`.
  - Cada linha do `traco_*.txt` é o MESMO quadro do começo ao fim.
- **Eventos por pacote:** captura com IOC em TODO pacote (`CAP_IOC_EVERY = 1`); saída com IOC em todo pacote no modo tardio (`every = 1`).
  - Então T1 e T10 não juntam vários pacotes num evento.
  - Nos modos não tardios, a saída tem IOC a cada 2 ou 32 pacotes, e T10 pode vir até 31 microquadros depois.
- **Sobrecusto:** desarmado, cada ponto custa uma leitura atômica. Armado, custa 1 leitura de CNTPCT + 4 escritas num anel pré-alocado de 2 MiB (~1,5 s).
  - O controle "sem instrumento" existe (`traco=0`) e não foi pareado com `traco=1` nas mesmas aberturas: o decomp_rt (#0219) só roda `traco=1`. Esse par vai para o pacote do Pi.

## 2. Os 252 µs

`[T10 − T1]` p50 = 252 µs (S1, carga 0, TAXAS_CONSOLIDADO). Por construção:
- **T1** fica no microquadro em que o evento IN foi tratado.
- **T10** fica no microquadro em que o evento OUT foi tratado, DEPOIS do microquadro em que o pacote foi servido.
- Logo `[T10 − T1] = (T9 − T0) + (T10 − T9) − (T1 − T0)`. Os dois atrasos de evento (xHCI + laço) não são observados e não se cancelam por hipótese.

Leitura (hipóteses, com teste):
- **Hp-a: os 252 µs têm ~1 microquadro de "relato da conclusão" (T10 − T9) que não é residência das amostras no Pi.**
  - **Sustenta:** mf_T10 − mf_T8 = 1 em quase todos os blocos (o pacote preenchido em T8 é servido no microquadro seguinte e o evento aparece no próximo). O traço já publica essa distribuição (`microquadros entre o posto (T8) e a conclusao vista (T10)`).
  - **Refutaria:** mf_T10 − mf_T8 = 0 (evento no próprio microquadro de serviço).
  - **Teste que decide:** agendar OUT por Frame ID (não SIA) para saber por construção o microquadro de serviço. É mudança de kernel: precisa do OK do usuário.
- **Hp-b: o S1 (252) contra o S2 (127) é 1 microquadro de espera do bloco no host** (`[T3 − T2]` 125 contra 0 µs, já medido na c2b). Isso está DENTRO do trecho instrumentado e é reduzível pelo SO.

## 3. O "fora do host" já publicado soma percentis independentes

`TAXAS_CONSOLIDADO` publica "fora do host = cadeia p50 − host p50" (1122–1248 µs).
- A cadeia vem dos CLIQUES (detecção no retorno) e o host vem dos BLOCOS do traço: são amostras diferentes e percentis independentes.
- Pela regra (b) da diretiva, isso deixa de ser usado como decomposição. Vale só como ordem de grandeza.

**Correção (só espaço de usuário, sem kernel):** decompor POR CLIQUE, com as MESMAS amostras.
- O clique sai num quadro de saída conhecido `w` (índice acumulado da fila PCM). O traço dá o pacote OUT `s(w)` (T8) e a conclusão (T10).
- O retorno é detectado num quadro de captura `c`. O traço dá o pacote IN que o trouxe (T1).
- Então, por clique:
  - **trecho de saída no host** = T10(s(w)) − escrita do clique;
  - **trecho de entrada no host** = detecção − T1(c);
  - **residual não localizado** = T1(c) − T10(s(w)). Isso inclui T10 − T9 (negativo para o residual), o barramento, a interface, os conversores e o cabo, e T1 − T0.
- A soma fecha EXATAMENTE o RTL daquele clique, sem somar percentis.

## 4. O que falta medir (vira pacote do Pi) e o instrumento necessário

1. **Decomposição por clique** (seção 3) nas 3 taxas × S1/S2 × guarda 0, com ≥ 5 aberturas por boot e 2 boots; registrar a fase da abertura. Só espaço de usuário (rig).
2. **`traco=0` × `traco=1` pareado** na mesma abertura (o sobrecusto da instrumentação na latência).
3. **Microquadro de serviço real** (T0/T9): agendamento por Frame ID ou leitura do MFINDEX no ponto de escrita do evento. Mudança de kernel (OK do usuário).
4. **Fora do Pi** (interface/conversores/cabo, ~10–11 microquadros): só com instrumento externo, analisador USB ou osciloscópio no DAC/ADC com referência do SOF. Sem ele, essa parcela fica declarada como residual não localizado; nenhuma causa é atribuída por exclusão.

Hipóteses H1–H10 da diretiva: pré-registro na entrega do pacote do Pi, com critérios, antes de rodar.

## 5. rtl_cliques.csv (pacote do P3, #0221: sessão `rtl_decomp`)

Uma linha por clique dentro da janela do traço (passos com `traco=1`, fora do aquecimento), em `rtl_decomp_b<boot>/t<Hz>/a<N>t/`.
- **Identificação:** `boot` (instante do boot em s Unix = relógio − uptime), `abertura` (1–5 do roteiro), `taxa_hz`, `modo` (S1/S2), `bloco`, `guarda_us`, `passo`.
- **Núcleos:**
  - `nucleo_rig_ini` e `nucleo_rig_fim`: núcleo do laço do rig no início do passo e na análise. Não é controlado: não há afinidade, por decisão do usuário.
  - `nucleo_audio`: 3, fixado pelo kernel (`AUDIO_CORE`). É declarado, não lido.
- **Tempos** (µs, relativos ao 1.º retorno, `instante_us` = µs desde o boot):
  - `rt_us` = `cadeia_us` = 2.º − 1.º retorno (o `lat2` do kernel);
  - `direto_us` = emissão → 1.º retorno;
  - `t1_us` = IN tratado que trouxe o 1.º retorno (≤ 0);
  - `t10_us` = conclusão do OUT do bloco do rig que começou nesse IN;
  - `t1_ret2_us` = IN tratado que trouxe o 2.º retorno;
  - `residual_us` = `t1_ret2_us − t10_us` (residual não localizado);
  - `fase_us` = fase de T1 no microquadro (−1 = sem ajuste).
- **Clique fora da janela:** fica fora do arquivo se não houver IN tratado até 250 µs antes da detecção, ou bloco casado até 1 ms antes. A contagem vai na linha `INFO varre_rtl_cliques`.
- **Controle:** a abertura `a<N>c` (`traco=0`) roda logo depois da `a<N>t`. É o par para medir o sobrecusto do instrumento no `rt_us`, comparado por abertura, não por clique.
