# Conformidade do driver de áudio USB com o USB Audio Class 2.0 e 3.0

Revisão do driver de áudio USB do LeanOS (`src/drivers/usb_audio.rs`, `src/drivers/xhci.rs`, kernel-rig `src/rigk.rs`) contra as
especificações USB Audio Class 2.0 e 3.0 (USB-IF). Complementa `docs/AUDIO.md` (o que é genérico e o que a Quantum assume).

**Como ler.** Cada ponto tem um veredito: **CONFORME**, **PARCIAL**, **NÃO CONFORME** ou **NÃO VERIFICÁVEL**.
**Limite desta revisão:** não tenho as especificações do USB-IF neste ambiente. Os números de seção abaixo são **de memória e
devem ser conferidos** (marcados `[§ conferir]`); onde o veredito dependia de ler o texto da especificação, está
**NÃO VERIFICÁVEL**. O que **foi verificado** é o comportamento do nosso código (linhas citadas) e, para a Quantum, os descritores
reais que o `lsusb` mostrou (UAC2 versão 2.00, clock interno programável, formato Type I de 4 B/24 bits, saída assíncrona com
endpoint de feedback `0x85`, entrada `0x83` com feedback implícito). As linhas de código valem para o commit desta revisão.

Abreviações: **UAC2** = *USB Device Class Definition for Audio Devices 2.0*; **Formats2** = *USB Audio Data Formats 2.0*;
**USB2** = *USB 2.0 Specification*.

## 1. UAC 2.0

### 1.1 Descritores

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas | Efeito na latência |
|---|---|---|---|---|---|
| Interface Association Descriptor (tipo 0x0B) | **CONFORME** (ignorado de propósito) | UAC2 §4.6 / USB IAD ECN | `usb_audio.rs` (o `_ => {}` de `describe`/`alts`) | Varremos as interfaces pela classe (1) e subclasse, sem depender do IAD. Funciona; não valida o agrupamento. | NEUTRO: só organização dos descritores |
| AudioControl: interface (classe 1, subclasse 1, protocolo 0x20) | **CONFORME** | UAC2 §4.7.1 | `describe` 36, `find_playback` 525 | O protocolo 0x20 é exigido; outros são recusados (ver §2 e UAC1 abaixo). | NEUTRO: só seleciona o driver |
| AC header (subtipo 0x01, `bcdADC`, `bCategory`) | **PARCIAL** | UAC2 §4.7.2 | `describe` (só imprime a versão) | A versão é lida e mostrada; `bCategory` e `wTotalLength` não são usados. | NEUTRO: informativo |
| Clock Source (0x0A): `bClockID`, `bmAttributes`, `bmControls` | **PARCIAL** | UAC2 §4.7.2.1 | `find_playback` 525 (pega só o **primeiro** id), `describe` | O id da primeira fonte é usado para `SET_CUR`/`GET_RANGE`. **`bmControls` (frequência só leitura/programável, validade) agora é impresso mas ainda não decide nada**: o driver sempre faz `SET_CUR`, mesmo se a frequência for só leitura. Na Quantum (clock "interno programável") funciona. | NÃO SEI: a fonte decide a taxa (amostras por pacote e atraso dos conversores), não o lead de software. Ver Taxa |
| Clock Selector (0x0B) e Multiplier (0x0C) | **NÃO CONFORME** (não seguidos) | UAC2 §4.7.2.2, §4.7.2.3 | `describe`, `clock_entities` 153 | Reconhecidos e listados; **o driver não segue a cadeia terminal → clock** (usa a primeira fonte). Aviso `audio-diag: AVISO ... fonte(s) de clock` quando há mais de uma fonte, seletor ou multiplicador. Interface com várias fontes pode receber o `SET_CUR` na errada. | NEUTRO na Quantum (fonte única); o PLL de um multiplicador seria atraso do hardware |
| Input/Output Terminal (0x02/0x03): tipos, `bCSourceID`, canais | **PARCIAL** | UAC2 §4.7.2.4, §4.7.2.5 | `describe` | Só impressos. O vínculo AS → terminal (`bTerminalLink`) e o clock do terminal não são seguidos. | NEUTRO: informativo |
| Feature Unit (0x06) | **PARCIAL** (ignorado) | UAC2 §4.7.2.8 | `describe` | Mudo/volume/ganho do aparelho não são tocados: o estado de fábrica vale. Um aparelho que parta mudo ficaria mudo (não visto na Quantum). | NEUTRO: ganho/mudo não passam pelo nosso caminho (se o aparelho tiver DSP próprio, o atraso é dele: NÃO SEI) |
| AS interface: alternate 0 (sem banda) e alternates > 0 | **CONFORME** | UAC2 §4.9.1, USB2 §9.6.5 | `setup_audio` 1501 | A alt 0 é o estado inicial; a alt de streaming só é selecionada depois do `SET_CUR` da taxa (a taxa só deve mudar com a interface em alt 0). | NEUTRO: a alternate só liga a banda isócrona |
| AS_GENERAL (0x01): `bFormatType`, `bmFormats`, `bNrChannels` | **CONFORME** (corrigido nesta revisão) | UAC2 §4.9.2 | `find_playback`/`find_capture` | **Agora exigem `bFormatType` = 1 (Type I) e `bmFormats` com o bit de PCM**; antes não conferiam. Mostra "SERVE/recusada" no `audio-diag`. | NEUTRO: recusar formato errado evita áudio errado, não muda o tempo |
| Format Type I (0x02): `bSubslotSize`, `bBitResolution` | **PARCIAL** | Formats2 §2.3.1.6 | `find_playback`, `diagnose` | Só aceita `bSubslotSize` = 4. **3 bytes e 2 bytes são recusados** com motivo (ver 1.3). | NEUTRO: 3 B vs 4 B muda a banda, não o tempo (o pacote é de 125 µs nos dois) |
| Endpoint isócrono de dados OUT/IN (padrão) | **PARCIAL** | UAC2 §4.10.1.1 | `find_playback` 525, `find_capture` 921 | Tipo de transferência isócrono é exigido. **`bInterval` ≠ 1 agora é recusado** (o driver agenda 1 pacote por microquadro); antes seria aceito e pacejado errado. O campo "multiplicador de transações" de `wMaxPacketSize` (bits 12..11) é ignorado (`& 0x7FF`, `usb_audio.rs` 124/236/564/814): serve enquanto o pacote cabe em 1 transação (≤ 1024 B; a Quantum usa 400 e 600 B). | NEUTRO na Quantum (bInterval 1). Um aparelho com bInterval 2 (250 µs) teria PIORA inerente (pacote a cada 250 µs); recusar evita agendar errado. Medir: `audio-diag` mostra o bInterval |
| Endpoint de áudio, classe-específico (0x25) | **NÃO VERIFICÁVEL** | UAC2 §4.10.1.2 | — | O descritor 0x25 não é lido (travas de amostragem, `bmControls` de pitch/overrun, `bLockDelay`). Não influenciou a Quantum. | NEUTRO: informativo |
| Endpoint de feedback explícito (isócrono IN, uso 1) | **CONFORME** | UAC2 §4.10.2.1 | `find_playback` (usage `(attr >> 4) & 3 == 1`), `on_event` 624 | Procura-se um IN isócrono de uso "feedback". `bInterval` do feedback não é exigido (a Quantum declara 4 = 8 microquadros; o anel de feedback é reabastecido por evento). | NEUTRO: o lead depende do atraso do evento (IOC) e da profundidade de fila, não do formato do valor. O feedback da Quantum tem intervalo 4 (1 ms): limita a velocidade de correção da taxa, não o lead |
| Feedback **implícito** (dados IN que dimensionam a saída) | **NÃO CONFORME** (não suportado) | UAC2 §3.? / USB2 §5.12.4.2 | `diagnose` | A saída sem endpoint de feedback explícito é recusada com a mensagem "feedback IMPLICITO ... ainda nao suportado". A **entrada** da Quantum usa "dados com feedback implícito", mas só como captura, sem dimensionar a saída. | NÃO SEI (pode MELHORAR): com feedback implícito o tamanho do próximo pacote OUT sairia do IN já recebido, sem esperar o evento de feedback, o que talvez permita fila menor. Não medido; só testável com um aparelho que precise (a Quantum usa feedback explícito na saída). Medir: `lead_t.sh` antes/depois |
| Saída adaptativa/síncrona (sem feedback) | **NÃO CONFORME** (não suportada) | USB2 §5.12 | idem | Recusada pelo mesmo motivo. | NÃO SEI: sem feedback o clock do host deriva; nenhum efeito conhecido no lead mínimo |

### 1.2 Requests de controle

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas | Efeito na latência |
|---|---|---|---|---|---|
| `SET_CUR`/`GET_CUR` da frequência (`CS_SAM_FREQ_CONTROL` = 1), `wIndex` = (clock << 8) \| interface AC | **CONFORME** | UAC2 §5.2.5.1.1 | `xhci.rs` 1255–1262 | `bmRequestType` 0x21/0xA1 (classe, interface), 4 bytes, taxa em Hz. Compara o `GET_CUR` com o pedido e falha se diferir. | NEUTRO no regime: só no boot. A taxa escolhida sim (ver Taxa) |
| `GET_RANGE` do clock (bRequest 0x02), layout de 2 B + 12 B por faixa | **CONFORME** | UAC2 §5.2.3.3 (bloco de parâmetros layout 3) | `xhci.rs` 1520–1540, `usb_audio.rs` 422 | Lê 2 B (quantas faixas) e depois a resposta inteira; decodifica mín/máx/passo (`parse_range`). Testado só com respostas sintéticas. | NEUTRO: só no boot |
| **Validade do clock** (`CS_CLOCK_VALID_CONTROL` = 2) após mudar a taxa | **NÃO CONFORME** (não verificado) | UAC2 §5.2.5.1.2 | — | O driver não pergunta se o clock "travou" depois do `SET_CUR`. Na Quantum não faltou (o áudio funciona), mas um clock externo/multiplicador pode levar tempo. Correção planejada: ler `bmControls` e só então fazer o polling (não feita: um `GET_CUR` de um controle ausente dá STALL, e um STALL no endpoint 0 sem tratamento poderia travar o aparelho; **melhor conferir o `bmControls` real da Quantum no dmesg antes**). | NEUTRO: só no primeiro milissegundo depois de trocar a taxa |
| Controle da frequência só leitura | **PARCIAL** | UAC2 §5.2.5.1.1 | `setup_audio` | `SET_CUR` é sempre enviado; se `bmControls` indicar leitura apenas, deveria só ler. | NEUTRO: só no boot |
| `SET_INTERFACE` (alt de streaming) | **CONFORME** | USB2 §9.4.10 | `xhci.rs` 1297–1299 | Primeiro `SET_CUR` da taxa, depois `SET_INTERFACE` da saída e da entrada. | NEUTRO: só no boot |
| Requests de feature unit (mudo, volume) | **NÃO VERIFICÁVEL** | UAC2 §5.2.5.7 | — | Não usados. | NEUTRO: não usado |

### 1.3 Dados e tempo

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas | Efeito na latência |
|---|---|---|---|---|---|
| Amostra de **4 bytes** (24 bits alinhados à esquerda) | **CONFORME** | Formats2 §2.3.1.? (Type I, PCM) | `xhci.rs` 429/512 (`v << 8`), 583/589 (`>> 8`) | 24 bits em um slot de 32, justificados à esquerda. Assume `bBitResolution` = 24 mesmo se o descritor disser 32. | NEUTRO: 24 em 32 vs 24 em 3 B muda a banda USB, não o tempo |
| Amostra de **3 bytes**, 2 bytes (16 bits) | **NÃO CONFORME** (não suportado) | Formats2 §2.3.1.6 | `diagnose` | Recusadas ("so aceito 4 B"). Cada uma exigiria só conversão nos laços de cópia (0,5 a 1 sessão). | NEUTRO: aceitar 3 B ou 16 bits não encurta o lead (só poupa banda) |
| Taxa por `SET_CUR`, 48 kHz padrão e outras no kernel-rig | **PARCIAL** | UAC2 §5.2.5.1.1 | `xhci.rs` 1215–1262 | Kernel normal: 48 kHz fixo. Kernel-rig: `audio.cfg`. As taxas declaradas são mostradas pelo `GET_RANGE`; ver `docs/AUDIO.md` §10. | MELHORA provável (hipótese): mais amostras por pacote de 125 µs, e o filtro de conversão do aparelho costuma gastar menos tempo em taxa maior. PIORA no DSP: o custo por pacote cresce (bloco 12 a 96 kHz, 24 a 192 kHz). Medir: `rig taxas` + kernel-rig (`taxas.txt`) e `nambench` blocos 12/24. Não medido |
| Feedback explícito: **Q16.16 em 4 bytes em high-speed** | **CONFORME** | USB2 §5.12.4.2 | `on_event` 624, `nominal` 1610 | Lido como 16.16 amostras/microquadro, o mesmo formato do Linux para high-speed; descartado se fora de ±12% do nominal (proteção extra, não da especificação). Para full-speed seria 10.14 em 3 bytes: não tratado (full-speed é recusado). | NEUTRO: o formato do feedback não muda o tempo |
| Pacote de tamanho **variável** por microquadro (5 a 7 amostras a 48 kHz etc.) | **CONFORME** | USB2 §5.12.4.2 | `queue_out` 497 (acumulador fracionário), `on_cap` (comprimento do evento) | A saída soma `fb` a um acumulador de 16.16 e envia a parte inteira; a entrada usa o comprimento real recebido. Limite de 32 amostras por pacote no código; a Quantum comporta 25. | NEUTRO: 1 amostra a mais ou a menos por pacote = ~21 µs de variação, desprezível frente ao lead |
| Velocidade: só **high-speed** (microquadro de 125 µs) | **PARCIAL** | USB2 §5.12 | `xhci.rs` 1517 | Full-speed (frame de 1 ms, feedback 10.14) é recusado com mensagem; super-speed recusado (`xhci.rs:1517` só aceita high-speed). | NEUTRO em high-speed. Full-speed (frame de 1 ms) teria PIORA inerente de até ~1 ms por pacote; recusar evita |
| Escolha da alternate setting | **PARCIAL** | UAC2 §4.9 | `find_playback`/`find_capture` | Pega a **primeira** alternativa que serve (4 B, PCM, bInterval 1, com feedback na saída), sem comparar canais/taxa com a necessidade. Uma interface com várias alternativas (por exemplo mais canais em taxas altas) pode escolher a menos adequada. | NÃO SEI: uma alternate com menos canais tem pacotes menores e talvez menos buffer no aparelho; não medido |
| Interrupt endpoint de status do AudioControl | **CONFORME** (ignorado) | UAC2 §6.1 | — | Ignorado. | NEUTRO: ignorado |

### 1.4 Robustez do parser (corrigido nesta revisão)

- **`describe()` podia dar panic** (acesso `d[4]` com `bLength` 4, e subtipo 0x24 com `bLength` 2 em `alts()`), derrubando o kernel
  com um descritor curto ou malformado. Agora todo campo é lido com acesso seguro e há um teste que trunca o descritor em todos
  os tamanhos e troca cada byte por valores de borda (`audiotest/tests/uac.rs`): **o teste achou o panic real** antes da correção.

## 2. UAC 3.0

Hoje o driver é **UAC2** e **só UAC2** (protocolo `0x20`).

| Ponto | Veredito | Referência `[§ conferir]` | O que o código faz | Efeito na latência |
|---|---|---|---|---|
| Protocolo da interface (`bInterfaceProtocol` = `0x30`) | **CONFORME** (reconhecido e recusado) | UAC3 §? (IP_VERSION_03_00) | `find_playback`/`find_capture` exigem 0x20 e ignoram 0x30; `describe` rotula "UAC3 (nao suportado)", `diagnose` diz "so aceito UAC2". **Corrigido:** antes os descritores de classe do UAC3 eram lidos pela rota do UAC1 e imprimiam linhas enganosas; agora um aviso "nao interpretado". Teste sintético: `uac3_e_reconhecido_e_recusado_sem_quebrar`. | NÃO SEI: a mecânica isócrona é a mesma (nenhum ganho esperado); não suportado |
| Cluster descriptors (canais por descritor de cluster, não `bNrChannels`) | **NÃO VERIFICÁVEL** | UAC3 (clusters) | Não lidos. O driver não monta nada de UAC3. | NEUTRO: informativo |
| Power domains, BADD (perfis de dispositivo básico), tipos de terminal novos | **NÃO VERIFICÁVEL** | UAC3 (power domain, BADD) | Ignorados (o descritor é recusado antes). | PIORA possível só ao ligar (recuperar um domínio de energia), NÃO SEI no regime |
| Strings via request (em vez de string descriptors) | **NÃO VERIFICÁVEL** | UAC3 | Não usado. | NEUTRO: informativo |
| Endpoint de feedback e formato do feedback no UAC3 | **NÃO VERIFICÁVEL** | UAC3 | Não conferido; o USB2 §5.12.4.2 vale igual. | NÃO SEI: não conferido; o USB2 §5.12.4.2 vale igual |

**O que faltaria para UAC3:** parser dos descritores novos (cabeçalho com `bCategory`, terminais por cluster, High Capability
Descriptors obtidos por request), descoberta de canais por cluster, tratamento de power domains, seleção de alternates por perfil
(BADD) e, para a maioria dos aparelhos, o mesmo caminho isócrono de hoje. **Vale a pena? Não agora**: a Quantum ES 2 é UAC2
(confirmado pelos descritores reais: versão 2.00, protocolo 0x20) e a Scarlett Solo 3ª geração **não foi confirmada** (o `dmesg`
dela dirá se é UAC2; o `audio-diag` já mostra). Até aparecer um aparelho UAC3 a testar, o esforço seria sem validação possível.

## 3. Desvios que podem causar erros reais (em ordem de risco)

1. **Clock com várias fontes, seletor ou multiplicador** (aparelhos mais complexos): o `SET_CUR` vai à primeira fonte, que pode não
   ser a do terminal de streaming. Hoje só gera um aviso `audio-diag`. *Não afeta a Quantum (fonte única).*
2. **Frequência só leitura** (clock fixo): `SET_CUR` poderia receber STALL e falhar a ligação do áudio com "SET_CUR da taxa". Correção
   barata depende de ler `bmControls` (agora impresso na linha da fonte de clock do `lsusb`/`dmesg`).
3. **Validade do clock não conferida**: possível ruído ou silêncio nos primeiros milissegundos após mudar a taxa (kernel-rig).
4. **Saída com feedback implícito ou sem feedback**: recusada (a interface não toca). É o desvio mais provável com a Scarlett.
5. **Amostras de 3 bytes ou 16 bits**: recusadas (a interface não toca).
6. **`bInterval` ≠ 1 no endpoint de dados**: antes mal agendado, agora **recusado com motivo** (corrigido).
7. **`bBitResolution` ≠ 24 com slot de 4 B** (por exemplo 32 bits): tratado como 24 (os 8 bits baixos viram ruído ou corte).
8. **Primeira alternate que serve** em vez da melhor para a taxa/canais.
9. **Descritor malformado**: antes podia dar panic no kernel; agora não (corrigido, com teste).

## 4. O que foi corrigido nesta revisão (barato e seguro)

- `describe` à prova de descritores curtos; `alts` sem acesso fora do limite (achado pelo teste de mutação).
- AS_GENERAL: exige Type I e PCM; `bInterval` = 1 nos endpoints de dados (saída e entrada).
- UAC3 rotulado e recusado, sem ser lido como UAC1.
- `bmControls` do clock impresso; aviso quando há mais de uma fonte, seletor ou multiplicador.
- Testes: `audiotest/tests/uac.rs` (conforme serve; não-PCM, `bInterval` 2, UAC3, múltiplas fontes; truncamento e mutação sem panic).

## 5. O que fica para depois (precisa do aparelho ou da especificação)

- Seguir terminal → clock (seletor/multiplicador) e usar `bmControls` (frequência programável, validade): conferir primeiro o
  `bmControls` real da Quantum e da Scarlett no `dmesg`.
- Feedback implícito, amostras de 3 bytes e de 16 bits, escolha da alternate por taxa/canais: dependem de um aparelho real que
  precise deles (a Scarlett, se for o caso).
- Ler o descritor classe-específico do endpoint (0x25) e os números exatos de seção: **NÃO VERIFICÁVEL sem as especificações**.

## 6. Efeito na latência (melhora, piora, neutro)

A coluna **Efeito na latência** das tabelas acima diz, para cada ponto e para a opção UAC3, se mexer nele **MELHORA**, **PIORA**,
é **NEUTRO** ou **NÃO SEI**, com a justificativa curta. Resumo do que realmente pode mexer no lead:

| O que | Efeito | Por quê |
|---|---|---|
| Taxa de amostragem mais alta | **MELHORA** (hipótese, não medido) | Mais amostras por pacote de 125 µs e, em geral, filtros de conversão mais curtos no aparelho; o custo de DSP por pacote sobe. |
| Feedback implícito | **NÃO SEI** (pode melhorar) | O tamanho do próximo pacote viria do IN já recebido, talvez com fila mínima menor. Só vale se aparecer um aparelho que o exija (a Quantum não). |
| `bInterval` > 1, full-speed | **PIORA** inerente | O pacote deixa de ser de 125 µs; o driver recusa esses aparelhos em vez de agendar errado. |
| UAC3 (power domains) | **PIORA possível só ao ligar** | Despertar de domínio de energia, sem efeito no regime. |
| Validade do clock, `bmControls`, amostra de 3 B ou 16 bits, escolha de alternate, feature unit, terminais, IAD | **NEUTRO** (alternate: NÃO SEI) | Mexem no boot ou na banda USB, não no tempo de um pacote nem na fila. |

**Correções feitas primeiro ("podem diminuir o lead sem arriscar a estabilidade"): nenhuma.** Nenhum dos desvios de conformidade encontrados
diminui o lead da Quantum: todos são NEUTROS no regime, ou NÃO SEI (e então dependem de medida em aparelho que ainda não existe). As
correções já feitas (parser seguro, Type I/PCM, `bInterval` 1, UAC3 rotulado) são de **estabilidade e diagnóstico**, não de
latência. O piso de 2,3 a 2,5 ms foi explicado em `docs/AUDIO.md` §12.1 (profundidade mínima da fila, ~18 pacotes; o modo tardio contorna), fora da conformidade UAC. *(Números de linha desta tabela revisados em 2026-12-03; podem envelhecer de novo.)*
Mudanças que **podem piorar** (por exemplo aceitar `bInterval` 2 ou full-speed) ficam **só documentadas**.

**Como medir o que for medível** (a mesma varredura do lead, `docs/AUDIO.md` §6):
- **Taxa:** `rig taxas` no roteiro + kernel-rig (`taxas.txt`: lead mínimo estável e total por taxa) e o `nambench` nos blocos 12 e 24.
- **Feedback implícito, alternate com menos canais:** exigem implementação e um aparelho; depois, `lead_t.sh` antes e depois e a
  comparação das linhas `RESUMO` (lead mínimo estável, total, jitter, perdas).
- **`bInterval` e velocidade:** o `audio-diag` já mostra (`bInterval`, "so high-speed"); a latência não se mede porque o driver recusa.
