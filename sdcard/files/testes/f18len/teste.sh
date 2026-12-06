# f18len (H-cache/H-len do Lab, gestora 2026-12-06 19:40; lab/data/derived/ir_perfil/F18_balao_nota.md): a MESMA f18 cortada no PC em
# 1000/1500/2000/3000/4000 ms (/irt1000.nbi .. /irt4000.nbi; 1500 e 3000 pedidos pelo Lab, gestora 20:12, H-cache/H-len nao decididas no #0213) e inteira (/irf18.nbi, 7067 ms), so cartao local. rig sim em bloco 6, N 20000, duas
# execucoes (repetibilidade). Previsao linear em particoes ~1,7/1,9/2,3 us de media; H-len sustenta se t1000 ficar entre 1,4 e 2,0 us,
# refuta se > 3 us; H-cache: media acima da linear a partir de 2000 ms. So CPU, ~1 min. Com `curto` (QEMU): N 300.
#passos 2
#passo_s 60
tstart
mkdir /testes/f18len/pk/ir
for t in 1000 1500 2000 3000 4000 do cp /irt$t.nbi /testes/f18len/pk/ir/t$t.nbi
cp /irf18.nbi /testes/f18len/pk/ir/t7067.nbi
ck pacote_f18len "test -f /testes/f18len/pk/ir/t7067.nbi"
NS=20000
test x$2 = xcurto && NS=300
for r in 1 2 do tstep "f18 cortada rig sim bloco 6 execucao $r" ; mkdir $1/sim$r ; rig sim /testes/f18len/pk n=$NS block=6 resultado=$1/sim$r
for r in 1 2 do tinfo custo_t1000_$r "$(grep 'INFO t1000:' $1/sim$r/resultado.txt)" ; tinfo custo_t1500_$r "$(grep 'INFO t1500:' $1/sim$r/resultado.txt)" ; tinfo custo_t2000_$r "$(grep 'INFO t2000:' $1/sim$r/resultado.txt)" ; tinfo custo_t3000_$r "$(grep 'INFO t3000:' $1/sim$r/resultado.txt)" ; tinfo custo_t4000_$r "$(grep 'INFO t4000:' $1/sim$r/resultado.txt)" ; tinfo custo_t7067_$r "$(grep 'INFO t7067:' $1/sim$r/resultado.txt)"
tend f18len $1/resultado.txt
exit 0
