# Medicao dos plugins LOPS no Pi 500

Pacote de teste: `docs/medicao-pi/rig.txt` (em `/pk/rig.txt`) + `/plugins/{gate,eq,octave,delay,mute,meter,metronome,tuner}.plg` (de `scripts\build-plugins.ps1`,
saida em `out\plugins\`). Rodar no Pi: `rig sim /pk n=6000` (N = 6000 blocos de 64 amostras, 48 kHz, bloco 64).
Registrar controlador xHCI/porta nao se aplica (so CPU). Nao ha modelo NAM nem IR no teste.

O `KNOWN` do rigpkg tem `cost_us` provisorio de 1,0 us para gate, eq, octave, delay, mute, meter, metronome e tuner: trocar pelos valores medidos no Pi.
O octave NAO entra em preset/rig padrao ate a medida. Criterio pre-registrado (gestora, 17:42): se o pior bloco do octave passar
de 50% do orcamento (667 us de 1333 us) OU houver qualquer bloco acima de 100%, espalhar a busca do SOLA por varios blocos
(a saida passa a diferir da do octave.rs; documentar o teste de qualidade); senao manter a versao igual ao original.

Medido no QEMU (raspi4b, TCG; nao representa o Pi 500), N=2000: octave media 8,7-10,7 us, pior 2518-3510 us (237-263% do bloco);
delay media 56-64 us, pior 348-404 us; gate+3 eq media 11 us, pior 116-133 us.
