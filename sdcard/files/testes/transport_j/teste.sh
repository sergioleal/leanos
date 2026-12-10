# transport_j (docs/transport/RELATORIO_PATAMAR_USB.md, H1/H2): por que o soak do T1 (#0242) ficou em 1036 us, 125 us ABAIXO do menor dos 20 inicios a 192 kHz (1161)?
# Achado de codigo (rig.rs): `rig inicios` (medir_inicio) e `rig soak` usam o MESMO adiantamento (125 | LATE): o confundidor "adiantamento" NAO existe. Diferencas reais: (a) soak tem 3 spins, inicios do T1 tinham carga=off; (b) o soak entra em processo novo, sem reiniciar o fluxo (owner_gone volta ao normal, soak liga o tardio ao vivo); (c) duracao.
# Pergunta: 1036 reaparece? Em qual condicao? Variavel: carga (off/on) nos 20 inicios; entrada do soak repetida. Constantes: 192 kHz, tardio 125 us, cadeia vazia, Quantum usb0 porta 2, 1 boot, nenhum inicio descartado.
# Ordem: A) 20 inicios carga=off (controle do T1: repete 1161/1286/1411?); B) 3 soaks de 1 min na entrada do T1; C) 20 inicios carga=on; D) 2 soaks de 1 min.
# Analise: python scripts/transport_fase_fina.py <pasta datada>\transport_j --t1 (so os 2 blocos de inicios) + INFO soak_total de cada soak curto.
# H1 (a carga dos 3 spins muda o degrau): sustenta: C no degrau mais baixo que A; refuta: A e C com a mesma distribuicao. H2 (sorteio do dispositivo, ha degrau 1036 que raramente aparece): sustenta: 1036 volta em algum inicio ou soak sem relacao com a carga; refuta: 1036 nunca aparece em 40 inicios e 5 soaks. H3 (a entrada do soak, mudanca ao vivo normal->tardio apos o processo anterior sair, escolhe o degrau): sustenta: os 5 soaks dao 1036 e os inicios nunca; refuta: soaks variam.
# ~20 min esperados; limite 4800 s (>=4x).
#passos 8
tstart
lsusb > $1/lsusb.txt
mkdir $1/ta
tstep "192 kHz: reabertura"
rig taxa $1/ta hz=192000
ckeq reabre 0 "$(grep -c FALHA $1/ta/resultado.txt)"
source /testes/transport_j/seq.sh $1 A_off off
for S in s1 s2 s3 do source /testes/transport_j/soak1.sh $1 B_$S
source /testes/transport_j/seq.sh $1 C_on on
for S in s1 s2 do source /testes/transport_j/soak1.sh $1 D_$S
lsusb > $1/lsusb_fim.txt
tend transport_j $1/resultado.txt
exit 0
