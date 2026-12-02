# Varredura sob CARGA: 2 processos `rig spin` (6 s cada, `rig spin`) ocupando CPU enquanto cada passo mede (modo atual e tardio).
# Rode: source /lead_carga.sh   (mesmo cabo do lead.sh). Compare as linhas RESUMO com as de lead.sh / lead_t.sh.
test -f /bin/rig || echo FALTA /bin/rig: o rig precisa estar numa tecla do D6, ele faz a carga com rig spin
echo lead_carga.sh: modo ATUAL com 2 processos de carga rig spin
rig spin 6 &
rig spin 6 &
audio lat 3.0 a q
rig spin 6 &
rig spin 6 &
audio lat 2.5 a q
rig spin 6 &
rig spin 6 &
audio lat 2.25 a q
rig spin 6 &
rig spin 6 &
audio lat 2.0 a q
rig spin 6 &
rig spin 6 &
audio lat 1.5 a q
echo lead_carga.sh: modo TARDIO com 2 spin de carga
rig spin 6 &
rig spin 6 &
audio lat 2.5 t q
rig spin 6 &
rig spin 6 &
audio lat 2.0 t q
rig spin 6 &
rig spin 6 &
audio lat 1.5 t q
rig spin 6 &
rig spin 6 &
audio lat 1.0 t q
rig spin 6 &
rig spin 6 &
audio lat 0.5 t q
rig spin 6 &
rig spin 6 &
audio lat 0.25 t q
echo lead_carga.sh: fim
