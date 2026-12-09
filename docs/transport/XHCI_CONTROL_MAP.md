# Transport: mapa de controle do xHCI (questão 5.2)

Para cada mecanismo: o que a **especificação** exige, o que o **nosso driver** faz hoje, de quem é o controle (driver / controlador / compartilhado)
e se há alavanca. Classes: **[especificação]** = texto do xHCI 1.2 (Intel, rev. 1.2b) / USB 2.0; **números de seção citados vêm de fontes secundárias
(patches do Linux, NetBSD, FreeBSD) e precisam ser conferidos no PDF**, não foram lidos nesta etapa; **[código]**; **[implementação]** = comportamento
do xHC do RP1, **ainda não conhecido** (o datasheet público do RP1 é rascunho e parcial; nenhuma fonte consultada descreve o agendador do xHC); **[hipótese]**.
Referências usadas (todas secundárias; ver §3): patches do Linux `xhci: isoc` (Frame ID/CFC/Missed Service), FreeBSD/NetBSD `xhci.c` (IST),
documentação Raspberry Pi (I/O controllers, RP1: 2 controladores xHCI atrás do PCIe 2.0 x4).

Princípio: o Inscenity OS é dono do driver. Limitações de driver convencional não são aceitas por padrão; limitações do **xHC** (hardware/firmware) são
fronteira. Cada linha separa as duas.

## 1. Tabela de mecanismos

Legenda de dono: **D** = driver; **C** = controlador; **D+C** = compartilhado. "Alavanca" = o que poderíamos mudar; "sem teste" = nunca variado nas campanhas.

| # | Mecanismo | Especificação (a conferir) | Nosso driver hoje | Dono | Alavanca e risco |
|---|---|---|---|---|---|
| M1 | **Microquadro de execução** (em qual mf cada TD roda) | o xHC executa um TD por ESIT conforme o *Interval* do contexto; `MFINDEX` conta mf; TDs consecutivos de um anel em execução vão para ESITs consecutivos (§4.11.2.5, 4.14.2) | todos os TDs com `SIA=1`: o xHC os põe "o mais cedo possível" e os encadeia | C (D influencia via M2) | alta: ver M2; risco de *Missed Service* se errarmos |
| M2 | **Frame ID + SIA** (TD ligado a um mf explícito, ou ASAP) | `SIA=1`: ignora Frame ID; `SIA=0`: o xHC compara o Frame ID (MFINDEX[13:3], 11 bits, **quadro de 1 ms**, não mf) com o índice atual; se já passou: *Missed Service Error* (cc 23) (§4.11.2.5, 6.4.1.3; com CFC, TDs "contíguos" podem omitir o ID) | `Frame ID` = 0, `SIA` = 1 em IN, OUT e feedback; `TBC`/`TLBPC` = 0 | D (escolha) + C (execução) | **candidata central da H3**: fixar o mf evita que a fase relativa entre IN e OUT dependa da hora das campainhas. Complexidade: acompanhar MFINDEX, tratar cc 23. **Semântica exata para HS com Interval < 8 mf: a verificar** (o Frame ID tem granularidade de quadro de 1 ms) |
| M3 | **Ordem de atendimento no mf** | não especificada entre endpoints periódicos; a alocação de banda (§4.14.2) obriga só a caber | desconhecida; sem controle explícito | **C** | só indireta (M5, M6, ordem de partida); **hipótese H2/H3**: a ordem poderia depender de DCI, da ordem em que os endpoints entram no agendamento ou do instante da 1ª campainha. Sem teste |
| M4 | **Antecedência das submissões (IST)** | HCSPARAMS2 [3:0] (bit 3: quadros em vez de mf): distância mínima, antes do mf de execução, a que o software deve ter o TD pronto para o pipeline funcionar (§5.3.4, 4.14.2) | o log imprime o IST (`xhci.rs:917`), o código **não o usa**; `docs/AUDIO.md` registra "IST = 1 mf" | D (cumprir) + C (declara) | **baixo**: com 32 TDs à frente (OUT) e 240 (IN) o IST é cumprido com folga. O valor **real** e a regra de "TD tarde" do RP1 precisam ser lidos (R4) |
| M5 | **Pendentes e transfer rings** | o xHC busca TRBs até achar ciclo inválido; profundidade livre | IN 240 TDs (≈ 30 ms), OUT 32 TDs de silêncio (≈ 4 ms, tardio) ou 464, feedback 128; 1 TRB por TD | D | **alta, barata, sem teste sistemático abaixo de 32**: descobrir a profundidade mínima de descritores (R5). Risco: underrun (cc 14) / ring overrun (cc 15) |
| M6 | **Campainha** (*doorbell*) | `DB[slot] = DCI`; avisa que há TRBs novos; um endpoint parado volta a rodar; o xHC mantém o fluxo enquanto houver TRBs válidos | `dsb sy` + `write32` MMIO a cada TD IN reposto (1 por mf) e a cada reposição de feedback e de saída | D | **baixa**: a campainha por pacote IN custa ≈ 1 µs de CPU, não de latência; a **ordem e o instante da campainha de partida** (FB → IN → OUT) é o que pode decidir a fase inicial (hipótese; B e C negativos) |
| M7 | **Contexto do endpoint** | *Interval*, *Mult*, *MaxBurst*, *MaxPacketSize*, *Average TRB Length*, *Max ESIT Payload* orientam a alocação de banda e prefetch; CErr=0 em isócrono | Interval 0/3; `MaxESIT` = `Avg TRB` = mps (400 / 600 B declarados), não o tamanho médio real | D (preenche) + C (usa) | **hipótese:** o *Average TRB Length* pode dimensionar o prefetch/reserva; `mps` é ≈ 2–4× o tamanho real a 48 kHz. Teste barato: valor real (R7). Sem dado |
| M8 | **Prefetch de descritores e dados** | implementação do xHC; o xHCI prevê busca antecipada de TRBs e dados (IST, 4.14.2) | desconhecido; dados escritos tarde (≈ 123 µs antes do prazo) e funcionam | **C** | a **janela de prefetch** define o "último instante seguro" (H5/H6). Medir por R2 |
| M9 | **Agendamento periódico e alocação de banda** | o xHC reserva banda por endpoint periódico no Configure Endpoint; falha se não couber (cc 12 *Bandwidth Error*) | um *Configure Endpoint* com os 3 endpoints; sucesso nos testes; banda ocupa ≤ 14 % do mf | D (pede) + C (reserva) | nenhuma (cabe em 14 %); a ordem dos 3 endpoints no comando não é relevante (indexados por DCI) |
| M10 | **Interrupters e Event Rings** | cada interrupter tem anel de eventos próprio e moderação (IMOD) | interrupter 1 só para o áudio; event ring de 1024 TRBs; IMAN.IE e IMOD **não** usados (polling) | D | **baixa**: já é o mínimo (polling, sem IRQ). IMOD deixa de importar sem IRQ; **hipótese**: o xHC pode agrupar eventos mesmo assim (explicaria Ho2); lê-se por R1 |
| M11 | **Missed Service Error / Ring Underrun/Overrun** | cc 23 quando um TD isócrono não pode ser servido no ESIT previsto; cc 14/15 quando o anel acaba (OUT/IN); o fluxo volta com SIA (spec: "start da próxima TD") | contados (`pk_in`, `pk_out`); nenhuma ação de recuperação além de seguir | C (sinaliza) + D (reage) | **informativa**: a recuperação define o **novo** deslocamento IN/OUT após um erro (hipótese: explica degraus pós-falha, `#0192` recuperação 5/6). Sem teste dirigido |
| M12 | **Endpoint state e Stop/Set TR Dequeue** | Stop Endpoint → Stopped; Set TR Dequeue Pointer; o xHC retoma na campainha | reinício leve do fluxo (`restart_light_inner`) | D | usado só no reinício; B (endpoints Running por campainha vazia) e C (anel de eventos do zero) foram **negativos** para o patamar |
| M13 | **Short Packet / residual** | resíduo do evento = bytes não recebidos | `got = mps − resíduo`; aceita cc 1 e 13 | D | nenhuma |
| M14 | **BEI / IOC** | IOC gera evento; BEI adia a interrupção, não o evento | IOC em todo IN e (tardio) todo OUT; BEI não usado | D | **baixa**: com polling, IOC em todo TD apenas garante `done` por pacote; reduzir o IOC do IN não reduz latência |
| M15 | **Extended capabilities / registradores de capacidade** | HCCPARAMS1/2 (CFC, CSC…), PAGESIZE, DBOFF, RTSOFF; *vendor-specific* | só HCSPARAMS1/2, HCCPARAMS1 (tamanho do contexto) | — | **leitura grátis**: um log único no init (R4) diz se o RP1 tem CFC, qual IST real, `PAGESIZE` e extensões do fabricante |

## 2. O que é de quem (síntese)

| | Driver (nós) | Controlador (xHC do RP1) | Desconhecido |
|---|---|---|---|
| Quais TDs existem e quando entram nos anéis | **sim** (M5) | — | profundidade mínima (R5) |
| Em qual mf um TD roda | só via Frame ID/SIA (M2), hoje delegado | executa | semântica exata em HS (a conferir) |
| Ordem IN/OUT/feedback dentro do mf | **não controlamos diretamente** | decide | se M5, M6, M7 ou a partida a influenciam (H2/H3) |
| Instante de busca de TRB e dados do OUT | — | decide | "último instante seguro" (R2) |
| Quando a conclusão é reportada | IOC (M14) | posta o evento | latência xHC→RAM→CPU (R1) |
| Banda / alocação | pede | aceita/recusa | — |

## 3. Referências (todas secundárias; lidas em resumo nesta sessão)

| Fonte | Uso | Observação |
|---|---|---|
| Intel, *eXtensible Host Controller Interface for USB, rev. 1.2b* | seções 4.10.3.2, 4.11.2.5, 4.11.2.5.2, 4.14.2, 5.3.4, 6.4.1.3 | **não lido**; seções citadas por patches; conferir texto |
| USB 2.0 Specification (Rev. 2.0), §5.6 (isócrono), §5.11.3 (sobrecarga), §5.12 (agenda/feedback) | tempos de barramento | **não lido**; sobrecarga de 38 B **a conferir** |
| USB Audio Class 2.0 (§4.10.1.1, §4.10.2.1) | endpoints de dados e feedback | usado via `docs/UAC.md` (conformidade do código) |
| Linux `drivers/usb/host/xhci-ring.c` (patches 2025–2026: CFC, Missed Service, SIA) | comportamento do cc 23, regra SIA/Frame ID | **resumo de lista de e-mail**; o código do Linux **não** é referência de desempenho nossa |
| FreeBSD/NetBSD `xhci.c` (IST) | uso do IST (MFINDEX + IST + 1) | resumo de patches |
| Raspberry Pi, *RP1 Peripherals* (rascunho) e docs "I/O controllers" | 2 xHCI, PCIe 2.0 x4, 5 Gb/s por controlador | **não localizada** descrição do agendador do xHC |
| Código do Inscenity OS (`src/drivers/xhci.rs`, `usb_audio.rs`) | tudo o que está em "driver hoje" | lido integralmente nas partes citadas |

**Pendências de leitura primária (decididas pela gestora):** xHCI rev. 1.2b §4.11.2.5 e §6.4.1.3 (Frame ID em HS com Interval < 8 mf), §4.14.2 (agendamento periódico),
§5.3.4 (IST); USB 2.0 §5.11.3; datasheet do RP1 para o IP do xHC. Nenhuma depende de experimento.
