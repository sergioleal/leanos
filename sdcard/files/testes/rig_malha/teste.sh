# FASES 1 e 2 do Player (sessao "Player no Pi"): latencia REAL pela cadeia, malha fechada: o clique de medida sai na fila de saida do rig
# (fase aleatoria no bloco), volta pela captura (1o retorno = direto), o rig o processa na cadeia (so ele passa: porta aberta) e escreve a
# saida, e o clique volta de novo (2o retorno = pela cadeia). Tabela unica N = 16/32/48/64/128/256/512, uma linha (malha_tabela) por N e modo:
#  passa    = passa-direto, SEM plugins (ganho + EQ), N = 16 32 48 64 128 256 512
#  pb       = /pb completo (NAM + 2 IR), N = 16 32 64 128; em 48/256/512 a linha sai "N/A: a IR so aceita 16/32/64/128"
#  pb-nam   = /pb so com o NAM (sem IR), N = 48 256 512
# 40 s por N no passa e 30 s nos demais. Argumento `curto` (so o QEMU): so passa N=64, 10 s.
tstart
test x$2 = xcurto && source /testes/rig_malha/um.sh $1 64 passa 10
test x$2 = xcurto && tend rig_malha $1/resultado.txt
test x$2 = xcurto && exit 0
cp /testes/rig_pb_estagios/rig_e1.txt /pb/rig_e1.txt
for n in 16 32 48 64 128 256 512 do source /testes/rig_malha/um.sh $1 $n passa 40
for n in 16 32 64 128 do source /testes/rig_malha/um.sh $1 $n pb 30
for n in 48 256 512 do source /testes/rig_malha/um.sh $1 $n pb 30
for n in 48 256 512 do source /testes/rig_malha/um_nam.sh $1 $n 30
tend rig_malha $1/resultado.txt
exit 0
