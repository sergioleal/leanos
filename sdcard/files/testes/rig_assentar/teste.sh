# Settle de uso (docs/AUDIO.md 26.6): `rig vivo passa` mede o round trip e reinicia o fluxo ate <= 1700 us (maximo 4 reinicios). Loopback Main 1 -> entrada 1, volume baixo. A linha `assentar` do resultado.txt diz o que aconteceu.
source /testes/rig/teste.sh $1 vivo passa secs=5
exit 0
