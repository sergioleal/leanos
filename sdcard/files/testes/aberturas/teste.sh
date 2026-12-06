# aberturas (docs/P99_POR_ABERTURA.md; gestora 2026-12-06 08:02): varredura de aberturas do autoconf. Por taxa (192, 96, 48 kHz):
# 10 reaberturas do fluxo USB (rig reabre=1) x 2 chamadas na mesma abertura; cada chamada mede S1 N=1mf e S2 PAREADOS na mesma
# abertura (rig bloco=ab ordem=alt), guarda 0, cadeia vazia, cargas 0 e 62,5 us/mf (+ 110 us/mf numa chamada de cada reabertura, alternando a 1a e a 2a, e na assentada) em ordem sorteada (semente no log), passos de
# 15 s, sem assentar; no fim de cada taxa 1 chamada assentada. Pre-registro: veredito por CHAMADA (pares S2-S1), nunca por clique.
# 1) simula=1: modelo no lugar do rig (so exercita o codigo e o resumo); 2) a varredura real (args do plano em $2..$5; ~80-90 min).
# Com `curto` (QEMU): a real roda so na taxa ativa, 2 reaberturas x 2 chamadas, passos de 3 s (nada disso decide).
# Matriz: 1 passo de tela por chamada (o autoconf publica "aberturas n/N"): simula 3 x 7 + real 3 x 21 + fim.
#passos 100
tstart
autoconf $1/simula aberturas=3 chamadas=2 taxas=192000,96000,48000 simula=1 semente=7
ck simula_resumo "grep 'varredura de aberturas:' $1/simula/resumo.txt"
ck simula_prereg "grep 'unidade = CHAMADA' $1/simula/resumo.txt"
ck simula_pareado "grep '48 kHz carga 62.50 PAREADO' $1/simula/resumo.txt"
ck simula_carga2 "grep '192 kHz carga 110.00 PAREADO' $1/simula/resumo.txt"
ck simula_veredito "grep 'veredito 192 kHz carga 0.00' $1/simula/resumo.txt"
ck simula_dois_niveis "grep 'mesma reabertura com o mesmo patamar' $1/simula/resumo.txt"
ck simula_passos "grep '108 passos de dados de 108 previstos' $1/simula/resumo.txt"
# 91 = 90 linhas de chamada + o cabecalho (que tem ",chamada,")
ck simula_csv "grep taxa_hz,config,nivel,carga_us_mf,boot,abertura,chamada,n_cliques,p50_us,p99_us,integro,direto_p50_us $1/simula/aberturas.csv"
ckeq simula_csv_chamadas 91 "$(grep -c ,chamada, $1/simula/aberturas.csv)"
ckeq simula_csv_reaberturas 54 "$(grep -c ,reabertura, $1/simula/aberturas.csv)"
test x$2 = xcurto && autoconf $1/real aberturas=2 chamadas=2 taxas=0 rapido=1 historico=/dados/testes/aberturas_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 aberturas=10 historico=/dados/testes/aberturas_hist
ck real_resumo "grep 'varredura de aberturas:' $1/real/resumo.txt"
test x$2 = xcurto || ck real_reabre "grep 'INFO reabre: ok' $1/real/relatorio.txt"
ck real_pareado "grep PAREADO $1/real/resumo.txt"
tinfo real_resumo "$(grep 'varredura de aberturas:' $1/real/resumo.txt)"
tinfo real_vereditos "$(grep veredito $1/real/resumo.txt)"
test x$2 = xcurto && ck curto_historico "test -d /dados/testes/aberturas_hist"
test x$2 = xcurto && tinfo curto_historico_pastas "$(ls /dados/testes/aberturas_hist)"
tinfo real_avisos "$(grep -c AVISO $1/real/relatorio.txt) avisos, $(grep -c ERRO $1/real/relatorio.txt) erros"
tend aberturas $1/resultado.txt
exit 0
