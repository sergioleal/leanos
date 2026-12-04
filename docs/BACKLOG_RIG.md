# Backlog do rig

- **Tirar a tela do laço de áudio do APP rig ao vivo** (2026-12-03). `draw()` limpa e reescreve a tela a cada 500 ms DENTRO do laço
  de áudio e o para por ms. O maior desses atrasos fica para sempre na fila de saída: foi a causa dos ~8 ms (docs/RIG.md §13.10).
  O `rig vivo` já mede com `tela=0`; o app precisa desenhar numa thread própria (syscalls 44/46), lendo só um retrato do estado.

## Depois da cadeia vazia (decisão do usuário, 2026-12-03: "não quero pensar em NAM e IR até ter a cadeia vazia acertada")
Adiados até a cadeia vazia estar acertada:
- NAM e IR;
- ganho com FP (motor reaproveitado no kernel-rig, hardfloat só no core 3);
- múltiplas cadeias;
- reverb.

Ordem atual, só cadeia vazia:
1. #0169 (tela=0 + aquecimento; a rodada tela=1 prova a causa no Pi);
2. rig de usuário perto do inline (~2,0 ms a 48k/N=6);
3. inline de 250 us → 125 us (passagem na mesma volta; medir por clique o slot escrito − safe e o deslocamento);
4. cadeia vazia nos N maiores (16/32/64/128) com o piso novo;
5. 96 kHz já ok (1,500 ms, +126 us); 192 kHz no backlog (docs/BACKLOG_CANAIS.md §6).
