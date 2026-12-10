# transport_i (docs/transport/RELATORIO_PATAMAR_USB.md, T1 enxuto): os degraus de 125 us do round trip tardio sao reproduziveis e estaveis?
# Pergunta (1): em 20 inicios por taxa (reinicio leve, SEM descartar nem reiniciar para escolher), qual a distribuicao dos degraus? Pergunta (2): o degrau obtido permanece em 10 min com carga normal (0 perdas, 0 underruns, jitter, sem voltar ao alto)?
# Variavel: nenhuma imposta (observacional). Constantes: 48/96/192 kHz, modo tardio, cadeia vazia, 3 spins so no soak, Quantum usb0 porta 2 (xHCI0), clique alinhado por inicio (10 s), 1 boot.
# Registro: por inicio p50/p99/max/perdidos/cliques + carimbos de fase (INFO fase_fina). Analise: python scripts/transport_fase_fina.py <pasta datada>\transport_i --t1 (tabela Boot|Taxa|P50|P99|P99,9|Max|Perdas|Degrau) e sem --t1 para fases.
# H2 (dispositivo sorteia o degrau por inicio): sustentada se os degraus se repetem em varios degraus por taxa sem variavel do host que os separe (T4/transport_h); H1/H3/alinhamento a mf: ja refutados. Estabilidade: refutada se o p50 do soak sair do degrau do ultimo inicio ou houver perda/underrun.
# Beneficio medido esperado: 0 a 500 us (amplitude dos degraus, 8-35%); utilizavel so se houver alavanca no host (T2, nao autorizado). Custo ~0 (nenhum instrumento novo). ~25 min esperados; limite 6000 s (>=4x).
#passos 7
tstart
lsusb > $1/lsusb.txt
for R in 48000 96000 192000 do source /testes/transport_i/taxa.sh $1 $R
tstep "soak de 10 min a 192 kHz no degrau do ultimo inicio (3 spins)"
mkdir $1/soak
rig soak $1/soak min=10 limite=900
ckeq soak_falha 0 "$(grep -c FALHA $1/soak/resultado.txt)"
tinfo soak_global "$(grep GLOBAL $1/soak/soak.txt)"
lsusb > $1/lsusb_fim.txt
tend transport_i $1/resultado.txt
exit 0
