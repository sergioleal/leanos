# /testes/bloqueio/rd.sh: UMA rodada do plano de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md).
# Uso: source /testes/bloqueio/rd.sh PASTA_DO_GRUPO ID PACOTE BLOCO CTRL SEGUNDOS [INSTR]   (ctrl = off | thread | laco; instr = 0 minima | 1 padrao | 2 completa, padrao 2; QU=1 no QEMU)
# Cada rodada tem a SUA pasta $1/$2 (pasta nova: se ja existe, a condicao falha em vez de misturar dados: bug do draw_ab).
tstep "$2 | $(date)"
test -d $1/$2 && ckeq pasta_nova_$2 nova repetida
mkdir $1/$2
I=$7
test x$I = x && I=2
E1=$8
test x$E1 = x && E1=x=0
E2=$9
test x$E2 = x && E2=x=0
GN=nucleo=guarda
test x$E1 = xnucleo=livre && GN=x=0
test x$E2 = xnucleo=livre && GN=x=0
test x$E1 = xnucleo=fora3 && GN=x=0
rig vivo $1/$2 pacote=$3 assentar=off block=$4 secs=$6 ctrl=$5 instr=$I $E1 $E2 $GN malha
test x$QU = x1 || ck rodou-$2 "grep vivo_custo_dist $1/$2/resultado.txt"
tinfo $2-config "pacote $3 bloco $4 ctrl $5 instr $I extra $E1 $E2 secs $6 | $(date)"
test x$QU = x1 || tinfo $2-custo "$(grep vivo_custo_dist $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-syscalls "$(grep vivo_syscalls_dist $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-gap "$(grep vivo_gap_audio $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-voltas "$(grep laco_voltas_longas $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-nucleos "$(grep vivo_nucleo_por_s $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-ctrl "$(grep vivo_ctrl $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-partida "$(grep vivo_partida $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-eventos "$(grep vivo_eventos $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-init "$(grep vivo_init_instantes $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-marcos "$(grep vivo_marcos_kernel $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-seq "$(grep vivo_sequencia $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-assim "$(grep vivo_assimetria $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-trava "$(grep vivo_trava_pcm $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-prontidao "$(grep vivo_prontidao $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-evolucao "$(grep vivo_evolucao $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-primeira "$(grep vivo_primeira_escrita $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-perdas "$(grep vivo_sem_perdas $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-acumulo "$(grep acumulo_entrada $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-instr "$(grep vivo_instr $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-efetivo "$(grep vivo_efetivo_decorrido $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-picos "$(grep vivo_picos $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-escrita "$(grep vivo_escrita_espera $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-kexp "$(grep 'vivo_kexp\|vivo_aquece_k1' $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-threads "$(grep vivo_threads $1/$2/resultado.txt)"
grep -q vivo_travou $1/$2/resultado.txt && tinfo $2-travou "$(grep -h 'vivo_travou\|vigia_laco\|vigia_nucleos' $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-direto "$(grep 'malha_direto\|vivo_config\|vivo_espera\|vivo_sincronia:\|vivo_fila_abs\|vivo_guarda:' $1/$2/resultado.txt)"
test x$QU = x1 && write $1/ok_$2.txt qemu
test x$QU = x1 && write $1/c_$2.txt qemu
grep -q 'bloco 6 amostras' $1/$2/resultado.txt && grep -q 'adiantamento 0.000 ms' $1/$2/resultado.txt && grep -q 'sincronia sync=3' $1/$2/resultado.txt && write $1/c_$2.txt ok
test -f $1/c_$2.txt || write $1/PARADA.txt $2 config_errada_bloco_guarda_ou_sync
test x$QU = x1 && write $1/w_$2.txt qemu
test x$8 = xsync=67 && grep -q 'modo=3' $1/$2/resultado.txt && write $1/w_$2.txt d
test x$8 = xsync=199 && grep -q 'modo=1 (WFE+SEV) variante=0' $1/$2/resultado.txt && write $1/w_$2.txt a
test x$8 = xsync=455 && grep -q 'modo=1 (WFE+SEV) variante=1' $1/$2/resultado.txt && write $1/w_$2.txt b
test x$8 = xsync=711 && grep -q 'modo=1 (WFE+SEV) variante=2' $1/$2/resultado.txt && write $1/w_$2.txt c
test -f $1/w_$2.txt || write $1/PARADA.txt $2 espera_errada
grep -q 'OK vivo_sem_perdas' $1/$2/resultado.txt && grep -q 'OK vivo_sem_gaps_5ms' $1/$2/resultado.txt && write $1/i_$2.txt audio
grep -q 'perdidos: 0 no retorno direto' $1/$2/resultado.txt && write $1/d_$2.txt h
grep -q 'OK malha_sem_perda_clique' $1/$2/resultado.txt && write $1/d_$2.txt h
test x$G14 = x1 && write $1/d_$2.txt cadeia
test -f $1/i_$2.txt && test -f $1/d_$2.txt && write $1/ok_$2.txt integra
test -f $1/ok_$2.txt || write $1/PARADA.txt $2
