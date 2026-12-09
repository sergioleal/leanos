# ponto.sh PASTA LEAD: reabre o fluxo a 48 kHz e roda 1 min de soak conforme com este lead.
mkdir $1/l$2
mkdir $1/l$2/a
mkdir $1/l$2/s
tstep "48 kHz: reabertura antes do lead $2 us"
rig taxa $1/l$2/a hz=48000
ckeq reabre:$2 0 "$(grep -c FALHA $1/l$2/a/resultado.txt)"
tstep "lead conforme $2 us (1 min)"
rig soak $1/l$2/s min=1 conforme=$2 limite=130
ckeq saida:$2 0 "$(grep -c 'FALHA saida_' $1/l$2/s/resultado.txt)"
tinfo saida:$2 "$(grep 'saida_fluxo' $1/l$2/s/resultado.txt)"
tinfo global:$2 "$(grep GLOBAL $1/l$2/s/soak.txt)"
