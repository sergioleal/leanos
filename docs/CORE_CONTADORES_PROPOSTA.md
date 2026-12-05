# Proposta de Core para o AutoConfig: contadores por pacote (2026-12-05, para decisão do usuário)

Nada disto foi implementado. Sem esta mudança, o AutoConfig roda com confiança máxima "média", e o relatório diz por quê.

## O quê

Contadores **atômicos** no driver de áudio USB, lidos pelo `audio_info` (syscall que já existe). Nada de alocação, log ou
armazenamento no caminho crítico, e nenhum buffer do xHCI é tocado.

| contador | onde incrementa | o que permite decidir |
|---|---|---|
| pacotes IN esperados (1 por microquadro desde o início do fluxo, pelo frame/MFINDEX) | conclusão do TRB isócrono de IN | IN perdido pelo controlador ou pelo aparelho (hoje invisível se o rig não percebe) |
| pacotes IN recebidos, com erro (código de conclusão ≠ sucesso) e vazios (0 bytes) | mesmo ponto | integridade na ENTRADA, antes do rig |
| histograma de quadros por pacote IN (0..N+2) | mesmo ponto (tamanho concluído / bytes por quadro) | separar pacote natural N+1 de fusão de vários pacotes (correção 2 do #0189) |
| pacotes OUT submetidos e concluídos, com erro ou atrasados | submissão e conclusão de OUT | integridade na SAÍDA, depois do rig; mostra o que o LATE_JUMPS com guarda 0 não conta |
| overruns da captura (anel cheio, quadros descartados) | escrita no anel de captura | descarte silencioso, hoje só visto como "perdidos na entrada" no rig |
| (opcional) leitura da config no boot (`/state/audio.cfg`: `rate=`) pelo kernel normal | início do fluxo | a sugestão aplicada valer para o sistema todo, não só para o rig e os apps |

## Onde

- `src/drivers/usb_audio.rs`: os contadores (estáticos `AtomicU32`/`AtomicU64`, como os que já existem para erros e underruns) e o texto do `audio_info`.
- `src/drivers/xhci.rs`: só a leitura do código de conclusão e do tamanho no ponto em que os TRBs de IN e OUT já são tratados. Nenhuma mudança de anel, de agendamento ou de buffer.
- Opcional: o `rate=` do `/state/audio.cfg` lido onde hoje o kernel-rig lê `/dados/testes/rig/audio.cfg`.

## Risco

- **Baixo a médio.** Cada contador é um incremento atômico (alguns ns) no caminho de conclusão. O custo é medido antes e depois.
- O risco real é mexer no arquivo do xHCI. Mitigação:
  - só leitura de campos já decodificados;
  - nenhuma mudança de lógica;
  - diff pequeno, revisado à parte.
- A leitura da config no boot muda o comportamento padrão. Mitigação: só `rate=`; se o arquivo não existe ou é inválido, fica como hoje (48 kHz); a taxa anterior fica guardada em `/state/audio_ultima_boa.cfg`.

## Como validar

1. **QEMU:** os contadores aparecem no `audio_info` e ficam em 0 sem áudio. A suíte de testes de sempre passa.
2. **Pi, Quantum a 192 kHz, cadeia vazia**, a mesma matriz reduzida do #0191 antes e depois da mudança:
   - latência p50 dentro do mesmo patamar;
   - custo por chamada igual (±0,5 µs);
   - envelope igual (123 µs/mf).
3. **Consistência:**
   - IN esperados = recebidos em passos íntegros;
   - quadros recebidos no rig = soma do histograma × quadros;
   - a 124 µs/mf (controle negativo), os contadores mostram onde está a perda: entrada, rig ou saída.
4. **Só depois disso** o AutoConfig passa a exigir os contadores e pode chegar à confiança "alta", com verificação em outro boot.
