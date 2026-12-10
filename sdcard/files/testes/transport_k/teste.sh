# transport_k (docs/transport/RELATORIO_PATAMAR_USB.md, H6; ULTIMO experimento da etapa de patamares USB): a troca de modo AO VIVO (tardio -> normal -> tardio, como a entrada de um soak) muda o degrau do round trip, sem reiniciar o fluxo e sem o processo terminar?
# Instrumento: `rig trocas` (so le contadores; sem mudar driver/DSP/blocos/bufferizacao). 192 kHz, tardio 125 us, sem carga, 1 boot, nada descartado.
# Ordem: reabertura; `rig trocas` = linha de base + 10 ciclos V1 (tardio->normal 0,5 s->tardio) + 5 ciclos V2 (so rechamar o tardio) de 30 s cada, em UM processo; depois 4 soaks de 1 min em processos novos (a entrada do T1/D, como controle do caminho owner_gone).
# O fluxo NAO reinicia em nenhum ciclo: cada linha traz reinicios_ok, out_q, pushed-done e MFINDEX mod 8 antes e depois (reinicios_ok deve ficar constante).
# Mudanca = |p50 - p50 do ciclo anterior| > 60 us. Chance de NAO mudar por acaso (sorteio entre 1161/1286/1411 como nos 60 inicios do T1/#0243): 0,43 por ciclo.
# CRITERIO DE ENCERRAMENTO (decidido antes de ver os dados):
#   H6 SUSTENTADA: V1 com >= 4 mudancas em 10 E V2 com <= 1 em 5 (a troca para o NORMAL importa, nao a rechamada).
#   H6 REFUTADA: V1 com 0 ou 1 mudancas em 10 (0,43^10 = 0,0002 se sorteasse a cada troca).
#   INCONCLUSIVA: V1 com 2-3 mudancas, ou V1>=4 e V2>=2 (a rechamada tambem muda: o efeito e do reset da "rodada" tardia, nao do modo normal).
#   Os 4 soaks: contam degraus e se ha mudanca entre soaks consecutivos (B1=B2=B3 x D1/D2 do #0243); nao decidem H6 sozinhos.
#   Encerramento: refutada, inconclusiva ou "so sorteio" => ENCERRAR a investigacao e registrar tudo no backlog. Sustentada => apresentar a solucao minima ANTES de qualquer implementacao (nada no driver sem decisao do usuario).
# Analise: INFO troca / trocas_resumo em <pasta>/trocas/resultado.txt; INFO soak_total de cada soak. ~15 min esperados; limite 3600 s (>= 4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
mkdir $1/ta
tstep "192 kHz: reabertura"
rig taxa $1/ta hz=192000
ckeq reabre 0 "$(grep -c FALHA $1/ta/resultado.txt)"
mkdir $1/trocas
tstep "trocas de modo ao vivo: base + 10 V1 + 5 V2 (30 s cada)"
rig trocas $1/trocas n=10 ctrl=5 seg=30
ckeq trocas_n 16 "$(grep -c 'INFO troca:' $1/trocas/resultado.txt)"
tinfo trocas_resumo "$(grep trocas_resumo $1/trocas/resultado.txt)"
for S in s1 s2 s3 s4 do source /testes/transport_k/soak1.sh $1 E_$S
lsusb > $1/lsusb_fim.txt
tend transport_k $1/resultado.txt
exit 0
