# autoconf (docs/AUTOCONFIG_PROPOSTA.md, secao 0): o LeanOS descobre a propria configuracao de audio. Este roteiro testa o PROCEDIMENTO:
# 1) simula=1: modelo do #0189/#0192 no lugar do rig (teto de integridade 123 us/mf, agregacao a partir de 120, S2 125 us abaixo, S1 N=4mf
#    com ocupacao residual depois da sobrecarga). A busca precisa achar S2, guarda 0, integridade ate 122,50, agregacao ate 119,38,
#    carga de operacao 113,13 us/mf, e eliminar o S1 N=4mf pela recuperabilidade (so exercita o codigo);
# 2) a busca real com o rig (Quantum, cadeia vazia; taxa do plano, ex. taxa=192000 em $2; S2 e S1 com N=1; passos de 30 s; ~45 min,
#    orcamento 180 min): piso, 4 fronteiras com refino, recuperacao com a fila amostrada 1/s (rig serie=1) e traco, confirmacao em
#    5 aberturas com traco (dispersao entre aberturas medida). Nada e aplicado: a sugestao fica em sugestao.cfg.
# Com `curto` (QEMU, aparelho falso): a busca real roda com rapido=1 exercita=1 (passos de 3 s; criterios no relatorio sem eliminar),
# so para as fases 1-4 rodarem com o rig de verdade (vigia real, serie da fila); nada disso decide.
# Matriz: 1 passo de tela por chamada do rig (o autoconf publica "autoconf n/N: ..."), numero variavel (busca adaptativa): o #passos
# abaixo e o maximo (simula com todos=1: 4 x 4 + 3 x 5 + 4 de validacao = 35 medidas; real: 2 x 4 + 2 x 5 + 4 = 22; mais o resultado
# de cada execucao). Validacao em camadas (usuario 2026-12-05 15:24): 1 controles, 2 outro boot, 3 aberturas reservadas, 4 contadores.
#passos 63
tstart
autoconf $1/simula simula=1 todos=1
ck simula_decidiu "grep sugerido: $1/simula/resumo.txt"
ck simula_s2 "grep 'modo=s2' $1/simula/sugestao.cfg"
ck simula_guarda0 "grep 'guarda=0' $1/simula/sugestao.cfg"
ck simula_integridade "grep 'envelope_us_mf=122.50' $1/simula/sugestao.cfg"
ck simula_operacao "grep 'carga_operacao_us_mf=113.13' $1/simula/sugestao.cfg"
ck simula_fonte "grep 'fonte_carga_operacao=agregacao' $1/simula/sugestao.cfg"
ck simula_integ_h1 "grep 'faltando so informativo (H1 sustentada no #0200' $1/simula/sugestao.cfg"
ck simula_recup_elimina "grep 'recuperacao NAO recupera (fora: recuperabilidade' $1/simula/resumo.txt"
tinfo simula_eliminado "$(grep 'fora: recuperabilidade' $1/simula/resumo.txt)"
ck simula_rampa "grep 'antes: 125.00 nao perdeu' $1/simula/resumo.txt"
ck simula_sobrecarga_cfg "grep 'sobrecarga_us_mf=' $1/simula/sugestao.cfg"
ck simula_patamares "grep 'm01 ' $1/simula/patamares.txt"
ck simula_latencia_primeiro "grep 'LATENCIA primeiro' $1/simula/resumo.txt"
ck simula_distancias "grep 'distancias do ponto' $1/simula/resumo.txt"
ck simula_aberturas "grep 'sensivel_abertura=nao' $1/simula/sugestao.cfg"
ck simula_dispersao "grep 'dispersao entre aberturas' $1/simula/resumo.txt"
ck simula_validacao_1 "grep 'validacao_1=OK' $1/simula/sugestao.cfg"
ck simula_validacao_3 "grep 'validacao_3=OK' $1/simula/sugestao.cfg"
ckeq simula_matriz 0 "$(grep -c DIVERGE $1/simula/matriz.txt)"
tinfo simula "$(grep sugerido: $1/simula/resumo.txt)"
test x$2 = xcurto && autoconf $1/real rapido=1 exercita=1 tempo=40
test x$2 = xcurto || autoconf $1/real $2 $3 historico=/dados/testes/autoconf_hist
ck real_relatorio "test -f $1/real/resumo.txt"
ck real_integ_conf "grep 'confianca da integridade' $1/real/resumo.txt"
ckeq real_matriz 0 "$(grep -c DIVERGE $1/real/matriz.txt)"
ck real_series "grep 'series da fila previstas' $1/real/matriz.txt"
tinfo real_matriz "$(cat $1/real/matriz.txt)"
tinfo real_confianca "$(grep confianca: $1/real/resumo.txt)"
tinfo real_veredito "$(grep decidi $1/real/resumo.txt)"
ck real_dispersao "grep 'dispersao entre aberturas' $1/real/resumo.txt"
ck real_validacao "grep 'validacao em camadas' $1/real/resumo.txt"
tinfo real_camada_1 "$(grep 'camada 1' $1/real/resumo.txt)"
tinfo real_camada_2 "$(grep 'camada 2' $1/real/resumo.txt)"
tinfo real_camada_3 "$(grep 'camada 3' $1/real/resumo.txt)"
tinfo real_camada_4 "$(grep 'camada 4' $1/real/resumo.txt)"
tinfo real_taxa "$(grep 'taxa:' $1/real/resumo.txt)"
test x$2 = xcurto && ck real_exercita_chegou_ao_fim "grep sugerido: $1/real/resumo.txt"
tinfo real_sugerido "$(grep sugerido: $1/real/resumo.txt)"
tend autoconf $1/resultado.txt
exit 0
