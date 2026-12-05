# rig_core1 = prova do Core fase 1 (contadores por pacote IN/OUT, op 22; docs/CORE_CONTADORES_PROPOSTA.md, ok do usuario 2026-12-05
# 12:27): o MESMO caminho do #0192 (rig_lcpc2) com a bateria reduzida, kernel novo contra o #0192. Mesmas condicoes: Quantum ES 2 em
# usb0 xhci0 porta 2 (posicao 3, posicao 1 vazia), 192 kHz (N=24), cadeia vazia, guarda 0, modo tardio, prime=0, fila=1, tela=0,
# aquecimento S1 descartado, traco T0-T10, integridade em todos os passos. Mudou SO o kernel (contadores atomicos Relaxed nos pontos ja
# tratados; nada de anel, buffer, agendamento ou alocacao) e o rig (le a op 22 antes/depois de cada passo, fora do laco; mede o custo).
# MATRIZ: troca de taxa (1) + 2 aberturas x (1 aquecimento + 6 cargas x 2 modos = 13) = 27 passos de tela; 24 de dados.
# Duracao estimada: 26 x ~32,7 s = ~14 min + troca e diag; limite 3600 s (4x).
# CRITERIOS PRE-REGISTRADOS (2026-12-05, antes de rodar; nao mudar depois de ver os dados):
# - COMPORTAMENTO IGUAL ao #0192, por carga e modo: p50 do round trip pela cadeia na mesma faixa do #0192 (+-1 microquadro = 125 us) e
#   o consumido por microquadro igual ao pedido em +-0,5 us; mesmo resultado de passo valido/invalido (0-123 validos, 124 invalido,
#   0 depois do 124 recupera).
# - CONTADORES: varre_pacotes em todos os passos; num passo valido IN erro 0, missed 0, overrun 0, OUT erro 0, underrun 0 e IN
#   faltando (esperados - concluidos) em +-2 pacotes; no 124 os contadores dizem ONDE perdeu (hipotese a testar, nao criterio).
# - CUSTO: custo_contadores (ns por evento IN, cache quente) registrado; < 1% do microquadro (1250 ns) esperado.
#passos 27
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
mkdir $1/t192000
tstep "192000 Hz: troca de taxa"
rig taxa $1/t192000 hz=192000
ckeq taxa_192000 0 "$(grep -c FALHA $1/t192000/resultado.txt)"
tinfo taxa_192000 "$(grep 'taxa_ativa:' $1/t192000/resultado.txt)"
tinfo matriz "a.txt 6 cargas (0 100 120 123 124 0) x S1/S2 de 30 s x 2 aberturas = 26 passos + troca de taxa; previstos 27"
source /testes/rig_core1/um.sh $1 a1 a 13 6 30
source /testes/rig_core1/um.sh $1 a2 a 13 6 30
mkdir $1/d192000
rig diag $1/d192000 secs=1
ckeq diag_192000 1 "$(grep -c 'diag:' $1/d192000/resultado.txt)"
lsusb > $1/lsusb_fim.txt
tend rig_core1 $1/resultado.txt
exit 0
