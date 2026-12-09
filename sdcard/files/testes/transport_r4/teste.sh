# transport_r4 (docs/transport/RELATORIO_JANELA_IN_OUT.md, R4): capacidades brutas do xHC do RP1, SO LEITURA.
# Pergunta: qual o IST bruto (HCSPARAMS2[3:0]) e o que declaram HCSPARAMS1/2/3, HCCPARAMS1/2 e PAGESIZE (CFC existe? IST em mf ou em quadros?)
# Variavel modificada: nenhuma (o kernel escreve UMA linha `xHCI caps:` em cada xHCI no boot). Constantes: o boot atual, sem audio ativo.
# Instrumentacao: a linha `xHCI caps: HCSPARAMS1=.. 2=.. 3=.. HCCPARAMS1=.. 2=.. PAGESIZE=..` no klog (um por controlador, xhci0 e xhci1).
# Sustenta: as duas linhas existem. (Interpretacao dos bits: CFC = HCCPARAMS1 bit 11; IST = HCSPARAMS2[3:0], bit 3 = quadros; fica no relatorio.)
# Refuta: linha ausente (kernel sem a instrumentacao). Beneficio: define se SIA=0 + Frame ID (R3b) e possivel e qual e o IST real. Encerra: valores arquivados.
# Funil: afeta o caminho IO->cadeia->IO? so o conhecimento do transporte; controlavel por projeto? o IST nao, o uso de Frame ID sim; custo: ~0; duracao ~10 s (limite 60 s).
#passos 1
tstart
tstep "log do xHCI (capacidades)"
klog $1/dmesg.txt
lsusb > $1/lsusb.txt
ckeq caps_linhas 2 "$(grep -c HCSPARAMS1= $1/dmesg.txt)"
tinfo caps "$(grep HCSPARAMS1= $1/dmesg.txt)"
tinfo ist "$(grep ' IST ' $1/dmesg.txt)"
tend transport_r4 $1/resultado.txt
exit 0
