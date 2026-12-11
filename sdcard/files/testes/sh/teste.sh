# Roteiro da sessao sh (shell, fc): docs/TESTES.md. $1 = pasta de resultados (/dados/testes/sh). Dura ~10 s.
# Usa os comandos de teste do shell: ck NOME cmd (OK se deu certo), ckeq NOME esperado obtido, tinfo, tmanual, tend.
# Area de trabalho no exFAT: $1/tmp (aninhado, redirecao, cp/mv/rm); no FAT do cartao: /testes/sh/tmp (caixa, nomes longos, Tab).
tstart
W=$1/tmp
F=/testes/sh/tmp
test -d $W && rm -r $W
test -d $F && rm -r $F

# --- variaveis, aspas, contas, $(...)
V=abc
ckeq variavel abc $V
ckeq variavel_chaves abc-x "${V}-x"
ckeq aspas_duplas "a b" "a b"
ckeq aspas_simples '$V' "$(echo '$V')"
ckeq escape_espaco "a b" a\ b
ckeq subst_cmd ok "$(echo ok)"
ckeq subst_varias_linhas "a b" "$(echo a; echo b)"
ckeq aritmetica 14 $((2+3*4))
ckeq aritmetica_parenteses 20 "$(( (2+3)*4 ))"
V2=4
ckeq aritmetica_variavel 9 $((V2*2+1))
ckeq aritmetica_resto 1 $((7%3))
ckeq status_dolar_interrogacao 1 "$(false; echo $?)"
ck e_e "true && true"
ck ou "false || true"
ck ou_curto "test 1 -eq 2 || test 2 -eq 2"
A=
for I in a b c do A=$A$I
ckeq for abc $A
A=0
for I in 1 2 3 4 do A=$((A+I))
ckeq for_soma 10 $A
ckeq for_subst "x y" "$(for I in x y do echo $I)"

# --- test
ck test_existe test -e $1
ck test_arquivo test -f /testes/sh/teste.sh
ck test_pasta test -d $1
ck test_texto test abc = abc
ck test_numero "test 3 -lt 10"
ckeq test_inexistente 1 "$(test -e /nao_existe_xyz; echo $?)"
ckeq test_numero_falso 1 "$(test 5 -lt 3; echo $?)"

# --- /dados (exFAT): pastas aninhadas, redirecao, cp, mv, rm, nomes longos
ck dados_mkdir mkdir $W
ck dados_mkdir_aninhado "mkdir $W/a && mkdir $W/a/b && mkdir $W/a/b/c"
ck dados_pasta_aninhada test -d $W/a/b/c
echo um > $W/r.txt
echo dois >> $W/r.txt
ckeq dados_redirecao "um dois" "$(cat $W/r.txt)"
ck dados_cp "cp $W/r.txt $W/a/b/c.txt"
ckeq dados_cp_conteudo "um dois" "$(cat $W/a/b/c.txt)"
ck dados_mv "mv $W/a/b/c.txt $W/a/b/d.txt"
ck dados_mv_destino test -f $W/a/b/d.txt
ckeq dados_mv_origem 1 "$(test -e $W/a/b/c.txt; echo $?)"
echo L > "$W/nome muito longo de arquivo para testar o exfat.txt"
ck dados_nome_longo "test -f '$W/nome muito longo de arquivo para testar o exfat.txt'"
ls $W > $W/ls.txt
ck dados_ls_mostra_nome "grep -q 'nome muito longo' $W/ls.txt"
# grep alem dos 16 KB (TXTBUF de 256 KB, OK do usuario 2026-12-07; o real_pareado do #0213 falhou com a linha no byte 18268):
# 150 linhas de 128 caracteres (VALMAX das variaveis; ~19,4 KB, abaixo do limite de 24 KB do >>) e a marca no fim
L=x
for I in 1 2 3 4 5 6 7 do L=$L$L
for I in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 66 67 68 69 70 71 72 73 74 75 do echo $L >> $W/grande.txt
for I in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 66 67 68 69 70 71 72 73 74 75 do echo $L >> $W/grande.txt
echo marca-depois-dos-16kb >> $W/grande.txt
ck grep_alem_de_16kb "grep -q marca-depois-dos-16kb $W/grande.txt"
ckeq grep_conta_linhas_grandes 150 "$(grep -c xxxxxxxx $W/grande.txt)"
ck dados_rm "rm $W/a/b/d.txt"
ckeq dados_rm_sumiu 1 "$(test -e $W/a/b/d.txt; echo $?)"
ck dados_rm_r "rm -r $W/a"
ckeq dados_rm_r_sumiu 1 "$(test -e $W/a; echo $?)"

# --- curingas (globbing): roteiro proprio (glob.sh), mesma contagem e mesma pasta de trabalho
source /testes/sh/glob.sh $1

# --- rm -r com muitos arquivos de nome longo (a listagem do kernel cabe em ~45 nomes por vez)
ck dados_muitos_mkdir mkdir $W/many
for I in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 do echo x > $W/many/arquivo_com_nome_bem_longo_numero_a$I.txt
for I in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 do echo x > $W/many/arquivo_com_nome_bem_longo_numero_b$I.txt
ck dados_muitos_criados "test -f $W/many/arquivo_com_nome_bem_longo_numero_b59.txt"
ck dados_muitos_rm_r "rm -r $W/many"
ckeq dados_muitos_sumiu 1 "$(test -e $W/many; echo $?)"

# --- mv e cp sobre arquivo existente substituem o destino
echo A > $W/s1.txt
echo B > $W/s2.txt
ck dados_mv_sobre_existente "mv $W/s1.txt $W/s2.txt"
ckeq dados_mv_substituiu A "$(cat $W/s2.txt)"
echo C > $W/s3.txt
ck dados_cp_sobre_existente "cp $W/s3.txt $W/s2.txt"
ckeq dados_cp_substituiu C "$(cat $W/s2.txt)"

# --- script com argumentos e exit
write $W/s1.sh 'echo $1-$2-$#'
ckeq source_argumentos x-y-2 "$(source $W/s1.sh x y)"
write $W/s2.sh 'exit 3'
source $W/s2.sh
ckeq exit_codigo 3 $?
write $W/s3.sh 'echo $0'
ckeq source_dollar0 $W/s3.sh "$(source $W/s3.sh)"

# --- FAT do cartao: a caixa conta, nomes longos, cp
ck fat_mkdir mkdir $F
echo A > $F/Caixa.txt
echo b > $F/caixa.txt
ckeq caixa_maiuscula A "$(cat $F/Caixa.txt)"
ckeq caixa_minuscula b "$(cat $F/caixa.txt)"
ckeq caixa_outra 1 "$(test -e $F/CAIXA.TXT; echo $?)"
echo L > "$F/nome de arquivo longo com espacos e Maiusculas.txt"
ck fat_nome_longo "test -f '$F/nome de arquivo longo com espacos e Maiusculas.txt'"
ck fat_cp_longo "cp '$F/nome de arquivo longo com espacos e Maiusculas.txt' $F/copia.txt"
ckeq fat_cp_conteudo L "$(cat $F/copia.txt)"

# --- Tab e edicao de linha (teclas simuladas por tedit)
touch $F/alfa_um.txt
touch $F/alfa_dois.txt
touch $F/unico_arquivo_xyz.txt
touch "$F/arquivo com espaco.txt"
TS_UNICA=1
tedit L "ech{T}"
ckeq tab_comando echo "$L"
tedit L "upd{T}"
ckeq tab_comando_de_bin update "$L"
tedit L "upd{T}x"
ckeq tab_comando_de_bin_um_candidato "update x" "$L"
PATH_ORIG=$PATH
PATH=/BIN
tedit L "upd{T}"
ckeq tab_path_com_caixa_errada update "$L"
PATH=
tedit L "upd{T}"
ckeq tab_path_vazio update "$L"
PATH=$PATH_ORIG
unset PATH_ORIG
tedit L "cat $F/unico_a{T}"
ckeq tab_arquivo "cat $F/unico_arquivo_xyz.txt" "$L"
tedit L "cat $F/al{T}"
ckeq tab_prefixo_comum "cat $F/alfa_" "$L"
tedit L "cat $F/arq{T}"
ckeq tab_nome_com_espaco 'cat '$F'/arquivo\ com\ espaco.txt' "$L"
tedit L 'echo $TS_UNI{T}'
ckeq tab_variavel 'echo $TS_UNICA' "$L"
tedit L "abc{L}{L}X"
ckeq edit_inserir_no_meio aXbc "$L"
tedit L "abc{H}Z"
ckeq edit_home Zabc "$L"
tedit L "abc{H}{E}!"
ckeq edit_end abc! "$L"
tedit L "abcd{L}{D}"
ckeq edit_delete abc "$L"
tedit L "abc{B}"
ckeq edit_backspace ab "$L"
tedit L "ab{L}{B}"
ckeq edit_backspace_no_meio b "$L"
tedit L "abcd{L}{L}{u}"
ckeq edit_ctrl_u_apaga_ate_o_inicio cd "$L"
tedit L "abcd{L}{L}{k}"
ckeq edit_ctrl_k_apaga_ate_o_fim ab "$L"
tedit L "echo foo bar{w}x"
ckeq edit_ctrl_w_apaga_palavra "echo foo x" "$L"
tedit L "echo foo bar {w}x"
ckeq edit_ctrl_w_pula_espacos "echo foo x" "$L"
tedit L "foo{w}x"
ckeq edit_ctrl_w_primeira_palavra x "$L"
tedit L "abc{a}Z"
ckeq edit_ctrl_a_inicio Zabc "$L"
tedit L "abc{a}{e}!"
ckeq edit_ctrl_e_fim abc! "$L"
tedit L "abc{b}{b}X{f}Y"
ckeq edit_ctrl_b_ctrl_f aXbYc "$L"
tedit L "abcd{b}{d}"
ckeq edit_ctrl_d_apaga_sob_cursor abc "$L"
tedit L "abcdef{L}{L}{L}{u}{k}Q"
ckeq edit_u_depois_k Q "$L"

# --- jobs, timeout
ck jobs_segundo_plano "hello &"
ck jobs_wait wait
timeout 1 spin
ckeq timeout_programa 124 $?
write $W/loop.sh 'for I in 1 2 3 4 5 6 7 8 9 10 do sleep 1'
timeout 2 source $W/loop.sh
ckeq timeout_script 124 $?
timeout 5 true
ckeq timeout_sem_estouro 0 $?

# --- limites: o sh nunca corta calado (#0184: a lista de cargas do rig foi cortada e o teste deu OK). Passou do limite = ERRO, status 2
# e o comando NAO roda. Limites: linha expandida 512 bytes, argumento de script 96, valor de variavel 128, argumentos de programa 255.
echo 'X=$1' > $W/arg.sh
B=012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345
source $W/arg.sh $B
ckeq limite_arg_script_96_ok 0 $?
ckeq limite_arg_script_96_inteiro $B $X
X=antes
source $W/arg.sh ${B}z
ckeq limite_arg_script_97_erro 2 $?
ckeq limite_arg_script_97_nao_rodou antes $X
source $W/arg.sh 0,20,40,60,80,100,110,115,118,120,122,124,126,126,124,122,120,118,115,110,100,80,60,40,20,0,0,20,40,60,80,100,110,115,118,120,122,124,126
ckeq limite_arg_script_lista_lcpc1_erro 2 $?
V=$B$B
ckeq limite_variavel_192_erro 2 $?
ckeq limite_variavel_192_nao_mudou abc $V
echo $B$B$B$B > $W/l384.txt
ckeq limite_linha_384_ok 0 $?
echo $B$B$B$B$B$B > $W/l576.txt
ckeq limite_linha_576_erro 2 $?
ckeq limite_linha_576_nao_rodou 1 "$(test -e $W/l576.txt; echo $?)"
echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
ckeq limite_linha_literal_600_erro 2 $?
naoexisteprog $B$B
ckeq limite_args_programa_192_passa 127 $?
naoexisteprog $B$B$B
ckeq limite_args_programa_288_erro 2 $?
unset B X

# --- historico (history e !): semeado com history -s; o arquivo do usuario e guardado e restaurado
HF=/dados/historico_sh.txt
test -f $HF && cp $HF $W/hist.bak
history -c
history -s echo um
history -s ls /dados
history -s echo dois
history -s echo dois
ckeq hist_ultimo "echo dois" "$(history -p '!!')"
ckeq hist_numero "echo um" "$(history -p '!1')"
ckeq hist_de_tras "ls /dados" "$(history -p '!-2')"
ckeq hist_prefixo "echo dois" "$(history -p '!echo')"
ckeq hist_contem "ls /dados" "$(history -p '!?dad')"
ckeq hist_no_meio_da_linha "sudo echo dois" "$(history -p 'sudo !!')"
ckeq hist_bang_literal "echo oi!" "$(history -p 'echo oi!')"
ckeq hist_nao_achou "!zzz: event not found" "$(history -p '!zzz')"
history -w
history > $W/h.txt
ckeq hist_sem_duplicata_seguida 3 "$(grep -c '  ' $W/h.txt)"
ckeq hist_arquivo_gravado 3 "$(grep -c o $HF)"
write $HF "echo carregado"
history -r
ckeq hist_recarrega_do_arquivo "echo carregado" "$(history -p '!!')"
history -c
history -s echo antes
history -s cat retorno.key
history -s echo SENHA=abc
history -s echo depois
history -w
ckeq hist_segredo_fora_do_arquivo "echo antes echo depois" "$(cat $HF)"
ckeq hist_segredo_continua_nas_setas "echo SENHA=abc" "$(history -p '!?SENHA')"
# 500 linhas: custo de gravar (o que cada Enter paga); o tempo vai no resultado como informacao
history -c
for I in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 do for J in 0 1 2 3 4 5 6 7 8 9 do for K in 0 1 2 3 4 5 6 7 8 9 do history -s comando de exemplo numero $I$J$K
history -T > $W/h500.txt
ck hist_teto_500_linhas "grep -q 'gravou 500 linhas' $W/h500.txt"
tinfo hist_gravar_500_linhas "$(history -T)"
history -c
ckeq hist_limpo "!!: event not found" "$(history -p '!!')"
test -f $W/hist.bak && cp $W/hist.bak $HF
test -f $W/hist.bak || history -c
history -r

# --- informacoes
tinfo pacote "$(cat /pacote.txt)"
tinfo relogio "$(date)"
tinfo uptime "$(uptime)"
tmanual cursor_visivel no Pi, abra o shell (tecla 4): o cursor aparece em video reverso e anda com as setas
tmanual tab_teclado no Pi, digite mid e Tab (completa midimon); Tab Tab lista as opcoes
tmanual fc_teclas no Pi, abra o fc (tecla 6): setas, Enter, F5 copia, F6 move, F7 pasta, F8 apaga, Insert marca

# --- limpeza e resultado
rm -r $W
rm -r $F
unset W F V V2 A I L TS_UNICA
tend sh $1/resultado.txt
exit 0
