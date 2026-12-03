# Minimo estavel de round trip COM A CADEIA, com a decomposicao medida (objetivo do usuario: "com todos os N medidos antes"). Para cada N e cadeia
# varre o lead (125 us; 250 us em N=256/512) de 2500 us para baixo, 5 s por passo, malha fechada pela cadeia, ate o 1o passo instavel (underrun,
# erro, perda, violacao de deadline ou clique perdido). Por N: varre_piso/varre_tabela, varre_decomp (decomposicao medida por passo),
# varre_resposta (a frase) e varre_evitavel. passa em N = 16 32 48 64 128 256 512; pb (NAM + 2 IR) em 16 32 64 128; pb-nam (so o NAM) em 48 256 512;
# em 48/256/512 o /pb completo sai N/A explicito (a IR so aceita 16/32/64/128). Duracao estimada ~20 min. limite=1800.
tstart
cp /testes/rig_pb_estagios/rig_e1.txt /pb/rig_e1.txt
for n in 16 32 48 64 128 do source /testes/rig_malha_varre/um.sh $1 $n passa 125
for n in 256 512 do source /testes/rig_malha_varre/um.sh $1 $n passa 250
for n in 16 32 64 128 do source /testes/rig_malha_varre/um.sh $1 $n pb 125
for n in 48 256 512 do source /testes/rig_malha_varre/um.sh $1 $n pb 250
for n in 48 256 512 do source /testes/rig_malha_varre/um_nam.sh $1 $n 250
tend rig_malha_varre $1/resultado.txt
exit 0
