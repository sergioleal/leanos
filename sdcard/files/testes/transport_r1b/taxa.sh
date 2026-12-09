# transport_r1b: scripts comuns (taxa.sh); as sessoes sao transport_r1b_192, _96 e _48. Pergunta: em que fase do microquadro o xHC escreve o dado IN na RAM e quanto antes do evento (T1)?
# Variavel: abertura do fluxo (2 por pacote). Constantes: Quantum usb0 p2, sem carga, sem clique. Instrumentacao: transport_exp.rs + rig sentinela (10 janelas de ~2,1 s). Sustenta: evento_menos_dado p50 > 5 us; refuta: p99 <= 1 us. Encerra: 2 linhas RESUMO por pacote.
# taxa.sh PASTA HZ: duas aberturas do fluxo; em cada uma, a sentinela do IN.
mkdir $1/t$2
mkdir $1/t$2/a1
mkdir $1/t$2/a2
tstep "$2 Hz: troca de taxa (abertura 1)"
rig taxa $1/t$2/a1 hz=$2
ckeq taxa_r1b:$2:a1 0 "$(grep -c FALHA $1/t$2/a1/resultado.txt)"
tinfo taxa_ativa_r1b:$2:a1 "$(grep 'taxa_ativa:' $1/t$2/a1/resultado.txt)"
tstep "$2 Hz a1: sentinela do IN (~25 s)"
mkdir $1/t$2/s1
rig sentinela $1/t$2/s1 janelas=10
ckeq sent_r1b:$2:a1 0 "$(grep -c FALHA $1/t$2/s1/resultado.txt)"
tinfo sent_r1b:$2:a1 "$(grep 'RESUMO sentinela' $1/t$2/s1/sentinela.txt)"
tstep "$2 Hz: reabertura (abertura 2)"
rig taxa $1/t$2/a2 hz=$2
ckeq taxa_r1b:$2:a2 0 "$(grep -c FALHA $1/t$2/a2/resultado.txt)"
tstep "$2 Hz a2: sentinela do IN (~25 s)"
mkdir $1/t$2/s2
rig sentinela $1/t$2/s2 janelas=10
ckeq sent_r1b:$2:a2 0 "$(grep -c FALHA $1/t$2/s2/resultado.txt)"
tinfo sent_r1b:$2:a2 "$(grep 'RESUMO sentinela' $1/t$2/s2/sentinela.txt)"
