# Roteiro de teste da sessao rig (contrato: docs/TESTES.md). $1 = /dados/testes/rig.
# Automatico e finito (~15 s), sem cabo nem guitarra: pacotes (/rig, /pb, /dados/rig), custo por bloco, presets,
# plugins, audio-diag/audio info (se houver aparelho USB), xHCI, MIDI e jitter do escalonador.
# O `rig selftest` grava resultado.txt (e audio-diag.txt, audio-info.txt, usb.txt) na pasta $1.
rig selftest $1
exit 0
