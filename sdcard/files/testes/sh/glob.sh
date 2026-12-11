# Curingas do shell (* ? [abc] [a-z] [!abc]). Chamado por teste.sh (source /testes/sh/glob.sh $1): usa W=$1/tmp e os ck/ckeq dele.
# --- curingas (globbing): * ? [abc] [a-z] [!abc] nos argumentos; so o ultimo componente; sem casar = texto literal; aspas e \ desligam
G=$W/g
mkdir $G
echo 1 > $G/a1.txt
echo 2 > $G/a2.txt
echo L > $G/b1.log
echo S > "$G/c d.txt"
echo Z > $G/Z.txt
echo O > $G/.oculto
mkdir $G/sub
echo S1 > $G/sub/x.txt
ckeq glob_estrela "$G/Z.txt $G/a1.txt $G/a2.txt $G/c d.txt" "$(echo $G/*.txt)"
ckeq glob_interrogacao "$G/a1.txt $G/a2.txt" "$(echo $G/a?.txt)"
ckeq glob_colchetes "$G/a1.txt" "$(echo $G/a[1x].txt)"
ckeq glob_faixa "$G/a1.txt $G/a2.txt" "$(echo $G/a[0-9].txt)"
ckeq glob_negacao "$G/a2.txt" "$(echo $G/a[!1].txt)"
ckeq glob_nao_pega_oculto "$G/Z.txt $G/a1.txt $G/a2.txt $G/b1.log $G/c d.txt $G/sub" "$(echo $G/*)"
ckeq glob_sem_casar_fica_literal "$G/*.xyz" "$(echo $G/*.xyz)"
ckeq glob_caixa_conta "$G/z*" "$(echo $G/z*)"
ckeq glob_aspas_duplas "$G/*.txt" "$(echo "$G/*.txt")"
ckeq glob_aspas_simples '*.txt' "$(echo '*.txt')"
ckeq glob_contrabarra "$G/*.txt" "$(echo $G/\*.txt)"
ckeq glob_so_ultimo_componente "$G/*/x.txt" "$(echo $G/*/x.txt)"
ckeq glob_sem_recursao "$G/sub" "$(echo $G/s*)"
GX=$G/a*.txt
ckeq glob_atribuicao_nao_expande "$G/a*.txt" "$GX"
ckeq glob_valor_entre_aspas_nao_expande "$G/a*.txt" "$(echo "$GX")"
cd $G
ckeq glob_relativo_no_cwd "a1.txt a2.txt" "$(echo a?.txt)"
cd /
ckeq glob_cat_varios "1 2" "$(cat $G/a*.txt)"
GA=
for GF in $G/a*.txt do GA=$GA.$GF
ckeq glob_for ".$G/a1.txt.$G/a2.txt" "$GA"
ck glob_rm_varios "rm $G/b?.log"
ckeq glob_rm_sumiu 1 "$(test -e $G/b1.log; echo $?)"
mkdir $G/dest
ck glob_cp_varios "cp $G/a*.txt $G/dest"
ck glob_cp_resultado "test -f $G/dest/a1.txt && test -f $G/dest/a2.txt"
ck glob_mv_varios "mv $G/a*.txt $G/Z.txt $G/sub"
ckeq glob_mv_sumiu 1 "$(test -e $G/a1.txt; echo $?)"
ckeq glob_mv_chegou "$G/sub/Z.txt $G/sub/a1.txt $G/sub/a2.txt $G/sub/x.txt" "$(echo $G/sub/*)"
ls $G/sub/*.txt > $W/ls_glob.txt
ckeq glob_ls_arquivos 4 "$(grep -c txt $W/ls_glob.txt)"
unset G GX GA GF
