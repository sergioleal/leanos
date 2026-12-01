# Varredura sob CARGA: 2 processos "spin" (4 s cada) ocupando CPU enquanto cada passo mede (modo atual e tardio).
# Rode: source /lead_carga.sh   (mesmo cabo do lead.sh). Compare as linhas RESUMO com as de lead.sh / lead_t.sh.
echo lead_carga.sh: modo ATUAL com 2 spin de carga
spin &
spin &
audio lat 3.0 q
spin &
spin &
audio lat 2.5 q
spin &
spin &
audio lat 2.25 q
spin &
spin &
audio lat 2.0 q
spin &
spin &
audio lat 1.5 q
echo lead_carga.sh: modo TARDIO com 2 spin de carga
spin &
spin &
audio lat 2.5 t q
spin &
spin &
audio lat 2.0 t q
spin &
spin &
audio lat 1.5 t q
spin &
spin &
audio lat 1.0 t q
spin &
spin &
audio lat 0.5 t q
spin &
spin &
audio lat 0.25 t q
echo lead_carga.sh: fim
