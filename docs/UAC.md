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

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas |
|---|---|---|---|---|
| Interface Association Descriptor (tipo 0x0B) | **CONFORME** (ignorado de propósito) | UAC2 §4.6 / USB IAD ECN | `usb_audio.rs` (o `_ => {}` de `describe`/`alts`) | Varremos as interfaces pela classe (1) e subclasse, sem depender do IAD. Funciona; não valida o agrupamento. |
| AudioControl: interface (classe 1, subclasse 1, protocolo 0x20) | **CONFORME** | UAC2 §4.7.1 | `describe` 36, `find_playback` 501 | O protocolo 0x20 é exigido; outros são recusados (ver §2 e UAC1 abaixo). |
| AC header (subtipo 0x01, `bcdADC`, `bCategory`) | **PARCIAL** | UAC2 §4.7.2 | `describe` (só imprime a versão) | A versão é lida e mostrada; `bCategory` e `wTotalLength` não são usados. |
| Clock Source (0x0A): `bClockID`, `bmAttributes`, `bmControls` | **PARCIAL** | UAC2 §4.7.2.1 | `find_playback` 501 (pega só o **primeiro** id), `describe` | O id da primeira fonte é usado para `SET_CUR`/`GET_RANGE`. **`bmControls` (frequência só leitura/programável, validade) agora é impresso mas ainda não decide nada**: o driver sempre faz `SET_CUR`, mesmo se a frequência for só leitura. Na Quantum (clock "interno programável") funciona. |
| Clock Selector (0x0B) e Multiplier (0x0C) | **NÃO CONFORME** (não seguidos) | UAC2 §4.7.2.2, §4.7.2.3 | `describe`, `clock_entities` 153 | Reconhecidos e listados; **o driver não segue a cadeia terminal → clock** (usa a primeira fonte). Aviso `audio-diag: AVISO ... fonte(s) de clock` quando há mais de uma fonte, seletor ou multiplicador. Interface com várias fontes pode receber o `SET_CUR` na errada. |
| Input/Output Terminal (0x02/0x03): tipos, `bCSourceID`, canais | **PARCIAL** | UAC2 §4.7.2.4, §4.7.2.5 | `describe` | Só impressos. O vínculo AS → terminal (`bTerminalLink`) e o clock do terminal não são seguidos. |
| Feature Unit (0x06) | **PARCIAL** (ignorado) | UAC2 §4.7.2.8 | `describe` | Mudo/volume/ganho do aparelho não são tocados: o estado de fábrica vale. Um aparelho que parta mudo ficaria mudo (não visto na Quantum). |
| AS interface: alternate 0 (sem banda) e alternates > 0 | **CONFORME** | UAC2 §4.9.1, USB2 §9.6.5 | `setup_audio` 1297 | A alt 0 é o estado inicial; a alt de streaming só é selecionada depois do `SET_CUR` da taxa (a taxa só deve mudar com a interface em alt 0). |
| AS_GENERAL (0x01): `bFormatType`, `bmFormats`, `bNrChannels` | **CONFORME** (corrigido nesta revisão) | UAC2 §4.9.2 | `find_playback`/`find_capture` | **Agora exigem `bFormatType` = 1 (Type I) e `bmFormats` com o bit de PCM**; antes não conferiam. Mostra "SERVE/recusada" no `audio-diag`. |
| Format Type I (0x02): `bSubslotSize`, `bBitResolution` | **PARCIAL** | Formats2 §2.3.1.6 | `find_playback`, `diagnose` | Só aceita `bSubslotSize` = 4. **3 bytes e 2 bytes são recusados** com motivo (ver 1.3). |
| Endpoint isócrono de dados OUT/IN (padrão) | **PARCIAL** | UAC2 §4.10.1.1 | `find_playback` 501, `find_capture` 773 | Tipo de transferência isócrono é exigido. **`bInterval` ≠ 1 agora é recusado** (o driver agenda 1 pacote por microquadro); antes seria aceito e pacejado errado. O campo "multiplicador de transações" de `wMaxPacketSize` (bits 12..11) é ignorado (`& 0x7FF`, `usb_audio.rs` 124/236/564/814): serve enquanto o pacote cabe em 1 transação (≤ 1024 B; a Quantum usa 400 e 600 B). |
| Endpoint de áudio, classe-específico (0x25) | **NÃO VERIFICÁVEL** | UAC2 §4.10.1.2 | — | O descritor 0x25 não é lido (travas de amostragem, `bmControls` de pitch/overrun, `bLockDelay`). Não influenciou a Quantum. |
| Endpoint de feedback explícito (isócrono IN, uso 1) | **CONFORME** | UAC2 §4.10.2.1 | `find_playback` (usage `(attr >> 4) & 3 == 1`), `on_event` 554 | Procura-se um IN isócrono de uso "feedback". `bInterval` do feedback não é exigido (a Quantum declara 4 = 8 microquadros; o anel de feedback é reabastecido por evento). |
| Feedback **implícito** (dados IN que dimensionam a saída) | **NÃO CONFORME** (não suportado) | UAC2 §3.? / USB2 §5.12.4.2 | `diagnose` | A saída sem endpoint de feedback explícito é recusada com a mensagem "feedback IMPLICITO ... ainda nao suportado". A **entrada** da Quantum usa "dados com feedback implícito", mas só como captura, sem dimensionar a saída. |
| Saída adaptativa/síncrona (sem feedback) | **NÃO CONFORME** (não suportada) | USB2 §5.12 | idem | Recusada pelo mesmo motivo. |

### 1.2 Requests de controle

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas |
|---|---|---|---|---|
| `SET_CUR`/`GET_CUR` da frequência (`CS_SAM_FREQ_CONTROL` = 1), `wIndex` = (clock << 8) \| interface AC | **CONFORME** | UAC2 §5.2.5.1.1 | `xhci.rs` 1255–1262 | `bmRequestType` 0x21/0xA1 (classe, interface), 4 bytes, taxa em Hz. Compara o `GET_CUR` com o pedido e falha se diferir. |
| `GET_RANGE` do clock (bRequest 0x02), layout de 2 B + 12 B por faixa | **CONFORME** | UAC2 §5.2.3.3 (bloco de parâmetros layout 3) | `xhci.rs` 1215–1235, `usb_audio.rs` 422 | Lê 2 B (quantas faixas) e depois a resposta inteira; decodifica mín/máx/passo (`parse_range`). Testado só com respostas sintéticas. |
| **Validade do clock** (`CS_CLOCK_VALID_CONTROL` = 2) após mudar a taxa | **NÃO CONFORME** (não verificado) | UAC2 §5.2.5.1.2 | — | O driver não pergunta se o clock "travou" depois do `SET_CUR`. Na Quantum não faltou (o áudio funciona), mas um clock externo/multiplicador pode levar tempo. Correção planejada: ler `bmControls` e só então fazer o polling (não feita: um `GET_CUR` de um controle ausente dá STALL, e um STALL no endpoint 0 sem tratamento poderia travar o aparelho; **melhor conferir o `bmControls` real da Quantum no dmesg antes**). |
| Controle da frequência só leitura | **PARCIAL** | UAC2 §5.2.5.1.1 | `setup_audio` | `SET_CUR` é sempre enviado; se `bmControls` indicar leitura apenas, deveria só ler. |
| `SET_INTERFACE` (alt de streaming) | **CONFORME** | USB2 §9.4.10 | `xhci.rs` 1297–1299 | Primeiro `SET_CUR` da taxa, depois `SET_INTERFACE` da saída e da entrada. |
| Requests de feature unit (mudo, volume) | **NÃO VERIFICÁVEL** | UAC2 §5.2.5.7 | — | Não usados. |

### 1.3 Dados e tempo

| Ponto | Veredito | Referência `[§ conferir]` | Código | Notas |
|---|---|---|---|---|
| Amostra de **4 bytes** (24 bits alinhados à esquerda) | **CONFORME** | Formats2 §2.3.1.? (Type I, PCM) | `xhci.rs` 429/512 (`v << 8`), 583/589 (`>> 8`) | 24 bits em um slot de 32, justificados à esquerda. Assume `bBitResolution` = 24 mesmo se o descritor disser 32. |
| Amostra de **3 bytes**, 2 bytes (16 bits) | **NÃO CONFORME** (não suportado) | Formats2 §2.3.1.6 | `diagnose` | Recusadas ("so aceito 4 B"). Cada uma exigiria só conversão nos laços de cópia (0,5 a 1 sessão). |
| Taxa por `SET_CUR`, 48 kHz padrão e outras no kernel-rig | **PARCIAL** | UAC2 §5.2.5.1.1 | `xhci.rs` 1215–1262 | Kernel normal: 48 kHz fixo. Kernel-rig: `audio.cfg`. As taxas declaradas são mostradas pelo `GET_RANGE`; ver `docs/AUDIO.md` §10. |
| Feedback explícito: **Q16.16 em 4 bytes em high-speed** | **CONFORME** | USB2 §5.12.4.2 | `on_event` 554, `nominal` 1305 | Lido como 16.16 amostras/microquadro, o mesmo formato do Linux para high-speed; descartado se fora de ±12% do nominal (proteção extra, não da especificação). Para full-speed seria 10.14 em 3 bytes: não tratado (full-speed é recusado). |
| Pacote de tamanho **variável** por microquadro (5 a 7 amostras a 48 kHz etc.) | **CONFORME** | USB2 §5.12.4.2 | `queue_out` 414 (acumulador fracionário), `on_cap` (comprimento do evento) | A saída soma `fb` a um acumulador de 16.16 e envia a parte inteira; a entrada usa o comprimento real recebido. Limite de 32 amostras por pacote no código; a Quantum comporta 25. |
| Velocidade: só **high-speed** (microquadro de 125 µs) | **PARCIAL** | USB2 §5.12 | `xhci.rs` 1213 | Full-speed (frame de 1 ms, feedback 10.14) é recusado com mensagem; super-speed não testado. |
| Escolha da alternate setting | **PARCIAL** | UAC2 §4.9 | `find_playback`/`find_capture` | Pega a **primeira** alternativa que serve (4 B, PCM, bInterval 1, com feedback na saída), sem comparar canais/taxa com a necessidade. Uma interface com várias alternativas (por exemplo mais canais em taxas altas) pode escolher a menos adequada. |
| Interrupt endpoint de status do AudioControl | **CONFORME** (ignorado) | UAC2 §6.1 | — | Ignorado. |

### 1.4 Robustez do parser (corrigido nesta revisão)

- **`describe()` podia dar panic** (acesso `d[4]` com `bLength` 4, e subtipo 0x24 com `bLength` 2 em `alts()`), derrubando o kernel
  com um descritor curto ou malformado. Agora todo campo é lido com acesso seguro e há um teste que trunca o descritor em todos
  os tamanhos e troca cada byte por valores de borda (`audiotest/tests/uac.rs`): **o teste achou o panic real** antes da correção.

## 2. UAC 3.0

Hoje o driver é **UAC2** e **só UAC2** (protocolo `0x20`).

| Ponto | Veredito | Referência `[§ conferir]` | O que o código faz |
|---|---|---|---|
| Protocolo da interface (`bInterfaceProtocol` = `0x30`) | **CONFORME** (reconhecido e recusado) | UAC3 §? (IP_VERSION_03_00) | `find_playback`/`find_capture` exigem 0x20 e ignoram 0x30; `describe` rotula "UAC3 (nao suportado)", `diagnose` diz "so aceito UAC2". **Corrigido:** antes os descritores de classe do UAC3 eram lidos pela rota do UAC1 e imprimiam linhas enganosas; agora um aviso "nao interpretado". Teste sintético: `uac3_e_reconhecido_e_recusado_sem_quebrar`. |
| Cluster descriptors (canais por descritor de cluster, não `bNrChannels`) | **NÃO VERIFICÁVEL** | UAC3 (clusters) | Não lidos. O driver não monta nada de UAC3. |
| Power domains, BADD (perfis de dispositivo básico), tipos de terminal novos | **NÃO VERIFICÁVEL** | UAC3 (power domain, BADD) | Ignorados (o descritor é recusado antes). |
| Strings via request (em vez de string descriptors) | **NÃO VERIFICÁVEL** | UAC3 | Não usado. |
| Endpoint de feedback e formato do feedback no UAC3 | **NÃO VERIFICÁVEL** | UAC3 | Não conferido; o USB2 §5.12.4.2 vale igual. |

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
