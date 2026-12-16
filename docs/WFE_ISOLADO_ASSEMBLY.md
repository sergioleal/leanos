# Assembly dos braços do microbenchmark do WFE isolado (build Pi 500, `llvm-objdump` do `leanos`, branch `claude/pkg-wfe`)

Dado = o que o compilador gerou (conferido no binário que vai ao Pi). Objetivo da inspeção: provar que **entre dois `wfe` de cada braço só há o que o desenho diz** (nenhum `ldxr/stxr` escondido em A, B, D, E; o `ldxr/stxr` só no C). Instruções procuradas: `wfe`, `sev`, `sevl`, `ldxr`, `ldaxr`, `stxr`, `stlxr`, barreiras (`dsb`, `dmb`, `isb`), `clrex`.

| Braço (M0) | Laço entre dois `wfe` (endereço: instrução) | LL/SC dentro do laço? |
|---|---|---|
| **A** `espera_a` | `ldar x8,[SEQ]; cmp x8,x0; b.ne saida; wfe; b ldar` (c7820–c7830) | **não** (4 instruções + `wfe`) |
| **B** `espera_b` | `wfe; ldr x8,[CNT_B]; add x8,x8,#1; str x8,[CNT_B]; ldar x8,[SEQ]; cmp; b.eq` (c7854–c786c) | **não** (`ldr/add/str` comuns; nenhum `ldxr`) |
| **C** `espera_c` | `wfe; ldxr x8,[CNT_C]; add; stxr w11; cbnz w11 (repete); ldar x8,[SEQ]; cmp; b.eq` (c7894–c78b0) | **sim** (`ldxr/stxr`, o alvo não tem `+lse`: não saiu `ldadd`) |
| **D** `espera_d` | `ldar x8,[SEQ]; cmp; b.eq` (c78c4–c78cc) | não; **sem `wfe`** (polling) |
| **E** `espera_e` | `ldaxr x8,[SEQ]; cmp; b.ne saida; wfe; b ldaxr` (c78e0–c78f0); na saída `clrex` | `ldaxr` arma o monitor, **sem `stxr`**; sem SEVL (ordem verificar→WFE correta: a escrita do produtor limpa o monitor e o evento fica pendente) |

Produtor (todos os braços): `stlr SEQ` (via `store(Release)`), e nos braços A–C `dsb ish; sev`; no D e no E **não há `sev`**. Medição M1 (`espera_m1<ARM>`): a mesma sequência de cada braço, mais `isb; mrs CNTPCT_EL0` antes e depois do `wfe` (c4554–c4568 no E), `sub`, `str` de acumuladores e `ldr/add/str` do histograma em **memória comum** (sem `ldxr/stxr`), e uma releitura `ldr SEQ` (comum) para classificar a acordada com/sem trabalho; o C-M1 mantém o `ldxr/stxr` do `fetch_add` (c44a0–c44ac) e o B-M1 o `ldr/add/str` do contador (c43dc–c43e4).

Conferência feita (busca no disassembly das funções `wfe_iso::*`): `sevl` e `stlxr` **não aparecem** em nenhum braço; `sev` só no produtor (A–C e no FIM de todos); `dsb ish` só no produtor.

Para comparar: o laço do braço A **do rig** (#0299/#0300, `esp_espera`) tem `ldxr/stxr` do histograma `ESP_W` depois de cada `wfe` (a1db8–a1dc4 naquele binário) e `udiv` por volta; é a diferença que o braço C reproduz de forma controlada.
