# transport_r1b (docs/transport/RELATORIO_JANELA_IN_OUT.md, R1b): SENTINELA DO IN. So leitura; nada e escrito em buffer entregue ao xHC.
# Pergunta: em que fase do microquadro (us desde a mudanca do MFINDEX) o xHC escreve os dados do IN na RAM, e quanto antes do evento de conclusao (T1)?
# Variavel: a taxa (192/96/48 kHz) e a abertura do fluxo (2 por taxa: rig taxa reinicia o fluxo). Constantes: Quantum em usb0 porta 2 (xHCI0), fluxo normal do
# kernel, nenhuma carga, sem clique, sem escrita de audio alem do silencio do kernel. Instrumentacao: kernel `drivers/transport_exp.rs` (opt-in; padrao nos TDs
# de captura entregues; leitura em laco ocupado no core 3, resolucao ~1-2 us) + `rig sentinela` (10 janelas de ~2,1 s = ~160000 pacotes por abertura).
# Metricas por abertura (linha `RESUMO sentinela:` no INFO do resultado): pacotes, dado visto, dmf do dado 0/1/2/3+, fase_dado, fase_meio, fase_evento,
# evento_menos_dado, evento_menos_meio (min/p1/p50/p99/max em us). Sustenta: evento_menos_dado p50 > 5 us estavel = o DSP pode comecar mais cedo sem mexer no xHC.
# Refuta: evento_menos_dado p99 <= 1 us. Beneficio potencial: ate evento_menos_dado us por bloco, sem mudar protocolo. Encerra: as 6 linhas RESUMO (3 taxas x 2 aberturas).
# Funil: afeta IO->cadeia->IO? sim, o instante em que o DSP pode comecar; controlavel por projeto? sim (driver); beneficio medido: o proprio resultado; custo: laco do core 3 mais lento so durante a medida.
# Duracao esperada: ~5 min (6 x (taxa ~15 s + sentinela ~25 s)); limite do plano 1200 s (>=4x).
#passos 12
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r1b/taxa.sh $1 192000
source /testes/transport_r1b/taxa.sh $1 96000
source /testes/transport_r1b/taxa.sh $1 48000
lsusb > $1/lsusb_fim.txt
tend transport_r1b $1/resultado.txt
exit 0
