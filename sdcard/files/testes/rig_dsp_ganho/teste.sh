# DSP P1 (ganho x sinal puro, A/B no mesmo boot; docs/AUDIO.md §26): laco de usuario no nucleo 2 (rt), soak alinhado no nucleo 3, saida descartada.
source /testes/rig/teste.sh $1 dsp etapa=ganho secs=10 reps=3 nucleo=2
exit 0
