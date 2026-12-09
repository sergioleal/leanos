# transport_h (docs/transport/RESEARCH_BACKLOG.md 7.9): o patamar do round trip tardio depende da fase FINA (sub-microquadro) das campainhas e dos 1os eventos do inicio do fluxo?
# Pergunta (1): em 14 inicios por taxa (reinicio leve), o patamar do clique (µs) se relaciona com os instantes, em µs, de: campainha OUT/IN/feedback e 1o evento OUT/IN/feedback (contador + MFINDEX)?
# Variavel: nenhuma imposta (observacional; a variacao vem dos inicios). Taxas 48/96/192 kHz, modo tardio, cadeia vazia, sem carga, Quantum usb0 porta 2 (xHCI0), clique alinhado por inicio, sem continuo, sem settle.
# H1 (fase fina OUT x IN): sustentada se o patamar agrupa por (t_out_db - t_cap_db) ou pela fase de out_db no microquadro; refutada se o mesmo valor de fase da patamares diferentes.
# H2 (ocupacao interna da Quantum): sustentada se a fase fina nao separa os patamares (nenhum delta/fase prediz).
# Beneficio medido esperado: 0 a 375 us (patamares de 125 us, 1513..1888 us). Utilizavel so se H1 valer (alavanca do host: fase de inicio); sob H2 nao ha alavanca no host.
# Instrumento: so leitura (2 carimbos de contador+MFINDEX por inicio, kernel xhci.rs/usb_audio.rs), nenhuma mudanca de fluxo. Analise: scripts/transport_fase_fina.py <pasta datada>/transport_h.
# ~9 min esperados (3 x (taxa ~20 s + 14 inicios x ~11 s)); limite 2400 s (>=4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
for R in 48000 96000 192000 do source /testes/transport_h/taxa.sh $1 $R
lsusb > $1/lsusb_fim.txt
tend transport_h $1/resultado.txt
exit 0
