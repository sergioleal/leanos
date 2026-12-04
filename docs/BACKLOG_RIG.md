# Backlog do rig

- **Tirar a tela do laço de áudio do APP rig ao vivo** (2026-12-03). `draw()` limpa e reescreve a tela a cada 500 ms DENTRO do laço
  de áudio e o para por ms. O maior desses atrasos fica para sempre na fila de saída: foi a causa dos ~8 ms (docs/RIG.md §13.10).
  O `rig vivo` já mede com `tela=0`; o app precisa desenhar numa thread própria (syscalls 44/46), lendo só um retrato do estado.
