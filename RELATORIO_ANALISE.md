# Análise técnica do LeanOS e ajustes sugeridos

> **Documento histórico (29/11/2026, base `0ea806d`).** Conferido em 2026-12-03: A01 (ELF), A02 (`readfile`), A04 (`create_begin` com `owner`), A05 (`sd-install` valida a imagem antes de mexer no boot), A06 (toolchain com os dois alvos) e A10 (FAT32 com VFAT/escrita, FP, lista de apps gerada pelo `build.rs`) já foram **corrigidos no código**. A03, A07, A08 e A09 não foram reverificados. Estado vigente: `docs/CONFORMIDADE.md`.

Data: 29/11/2026  
Projeto: `C:\tmp\apps\Raspberry Pi 500\os`  
Base Git: `0ea806d`, considerando também as alterações locais existentes.

## Parecer executivo

O LeanOS tem uma base funcional expressiva para um sistema operacional de estudo: separação entre arquitetura, placa e drivers; isolamento de processos por tabelas de páginas; execução multicore; aplicativos; FAT32 com criação de arquivos; e inferência NAM com caminho escalar e NEON. A compilação e os testes executados nesta análise passaram.

A prioridade recomendada é fortalecer as fronteiras entre dados externos e kernel, especialmente o carregador ELF, a leitura de arquivos e a validação FAT32. Em seguida, tornar as operações de escrita explicitamente transacionais e tornar os testes de integração mais rigorosos. As otimizações de áudio devem avançar acompanhadas de uma investigação reproduzível da divergência paralela já registrada no projeto.

**Passar nos testes atuais não demonstra robustez contra entradas corrompidas nem atendimento a prazos de áudio.** Um ELF de apenas quatro bytes com a assinatura correta provoca panic no carregador atual; esse comportamento foi reproduzido usando o arquivo original do parser em um harness de host.

## Escopo e método

- Leitura de README, PLAN, manifests, scripts e componentes centrais de memória, processos, syscalls, filesystem e NAM; inspeção seletiva de drivers e assembly de contexto.
- Compilações para `virt`, `raspi4b` e `pi500`.
- Testes NAM no host, teste integrado dos aplicativos no QEMU e duas sondagens isoladas do parser ELF.
- Sem alterações no código de produção e sem instalação em cartão físico.
- Alterações preexistentes preservadas em `src/drivers/mailbox.rs`, `src/syscall.rs` e `user/src/bin/nambench.rs`.

Esta é uma revisão técnica dirigida, não uma auditoria exaustiva de todos os acessos `unsafe`, registradores de dispositivos ou caminhos de concorrência. Não houve validação no Pi 500 físico nesta execução. As conclusões usam o repositório e as ferramentas locais; não foi realizada pesquisa externa.

## Validações executadas

Ambiente observado: Windows/PowerShell, `rustc 1.100.1` e `cargo 1.100.1`.

| Verificação | Resultado | Alcance |
|---|---|---|
| `scripts/build.ps1 -Board virt` | Passou | Gerou `out/leanos-virt.img`, 3.594.456 bytes |
| Build `qemu`, executado pelo teste de apps | Passou | Gerou imagem, DTB e SD FAT32 de teste |
| `scripts/build.ps1 -Board pi500` | Passou | Gerou `out/leanos.img`, 3.601.048 bytes; sem boot físico |
| `cargo test --offline --release --manifest-path nam/Cargo.toml --target x86_64-pc-windows-msvc -- --nocapture` | 6 testes passaram | Invariância de bloco, oráculo f64, reset, seleção de submodelo, parser e modelos reais |
| Referências NumPy locais | Passou para Mesa e JCM800, dois submodelos cada | Maior erro absoluto reportado: aproximadamente `8,79e-7` |
| `scripts/qemu-apps-test.ps1 -Seconds 32` | Passou | Calculadora, screenshot, MIDI, shell e cinco apresentações do menu |
| `python scripts/make-ui-icons.py --check` | Passou | Registro de aplicativos e assets |
| Harness do ELF com quatro bytes `7F 45 4C 46` | Panic confirmado | Acesso a `img[4]` em `src/task/elf.rs:28` |
| Harness do ELF com cabeçalho sem segmentos e entrada na faixa de usuário | Aceitação confirmada | Retornou `Ok(entry)` apesar de nenhuma página ter sido mapeada |

O harness está em `out/review-elf-harness.rs`, com executável em `out/review-elf-harness.exe`. Ele inclui o parser original e substitui somente as dependências de MMU por stubs; os dois casos exercitados não precisam alocar páginas. Os testes passam quando confirmam os comportamentos problemáticos, e não quando demonstram uma correção.

O teste integrado registrou `SCR00001.BMP` na imagem SD virtual. Seus registros estão em `out/test-serial.txt` e `out/test-screen.png`. Esses arquivos são artefatos locais ignorados pelo Git. A suíte do host não exercita o caminho NEON AArch64; o teste integrado de apps também não valida inferência NAM ou dispositivos USB físicos.

Todos os builds emitiram aviso do compilador sobre o uso de `target-feature=-strict-align` no programa hardfloat; ver A06.

## Achados e recomendações priorizadas

Prioridades: **P1** = corrigir antes de ampliar uso ou confiar em entradas externas; **P2** = próximo ciclo de estabilização; **P3** = manutenção. “Confirmado” indica comportamento reproduzido; “inspeção” indica evidência no código sem reprodução integral do cenário.

### A01 — P1 — Carregador ELF pode causar panic no kernel

**Evidências:** [src/task/elf.rs](src/task/elf.rs), linhas 24–54 e 81–84. **Confirmado parcialmente por execução.**

Depois de conferir apenas os quatro bytes da assinatura, o carregador acessa `img[4]` e `img[5]` diretamente. Um arquivo contendo apenas a assinatura válida já provoca panic. `SYS_SPAWN` lê arquivos e os entrega a esse carregador; portanto, um executável truncado pode interromper o core que o processa e comprometer a disponibilidade do sistema, em vez de simplesmente falhar o spawn.

Também faltam validações de `phentsize`, da relação `filesz <= memsz` e das somas usadas para localizar cabeçalhos e dados. O ponto de entrada só precisa estar na faixa virtual de usuário, sem comprovação de que pertence a uma página executável. A aceitação de um ELF sem segmentos foi reproduzida no host.

**Ajuste:** validar o cabeçalho completo antes de indexar; usar `get`, `checked_add` e `checked_mul` para todos os offsets e tamanhos; exigir formato ELF suportado e cabeçalhos de programa válidos; rejeitar segmentos inconsistentes; verificar se a entrada corresponde a um mapeamento executável. Definir a política para segmentos sobrepostos e páginas simultaneamente graváveis e executáveis.

**Critério de aceite:** corpus de arquivos truncados em cada posição, offsets extremos, segmentos inválidos e entrada não executável deve retornar erro sem panic, vazamento ou publicação de processo. A entrada válida deve continuar executando nos três alvos.

### A02 — P1 — Leitura integral de arquivo permite esgotar o heap do kernel

**Evidências:** [src/syscall.rs](src/syscall.rs):174, [src/fs/mod.rs](src/fs/mod.rs):109, [src/fs/fat32.rs](src/fs/fat32.rs):143 e 210, [src/mm/heap.rs](src/mm/heap.rs):13. **Inspeção.**

`sys_readfile` carrega o arquivo inteiro antes de copiar o mínimo entre seu tamanho e o buffer do usuário. O heap do kernel é fixo em 32 MiB. Assim, um arquivo maior que a memória disponível pode provocar falha de alocação mesmo que o chamador peça poucos bytes. A validação do buffer de destino acontece somente depois da leitura. O spawn compartilha o problema de carregar integralmente imagens sem limite explícito.

**Ajuste:** validar o destino antecipadamente; introduzir leitura por offset e tamanho, com limite de transferência por syscall; impor limite para tamanho de executável e quantidade de processos; propagar falha de reserva com `try_reserve` onde houver dados variáveis controláveis. Futuramente, oferecer `open/read/close` com estado por processo.

**Critério de aceite:** ler um buffer pequeno de arquivo maior que 32 MiB sem carregar tudo no heap; ponteiro inválido deve falhar antes da operação SD; imagem grande deve ser rejeitada de forma controlada.

### A03 — P1 — FAT32 não valida suficientemente a geometria e as cadeias

**Evidências:** [src/fs/fat32.rs](src/fs/fat32.rs):78–160 e 328–350. **Inspeção.**

O mount verifica setor de 512 bytes e alguns campos básicos, mas aceita combinações inconsistentes de setores reservados, número de FATs, total de setores, capacidade da FAT e cluster raiz. `cluster_lba` subtrai 2 sem verificar o cluster; `next_cluster` não restringe o valor ao total de clusters do volume e inclui valores reservados/bad cluster no intervalo considerado encadeável.

`read_chain` possui limite de bytes, mas não detecta ciclos: uma cadeia circular pode ser apresentada como dados repetidos até esse limite. O percurso de diretório em `add_dir_entry` não tem esse limite. Arquivos com cadeia menor que o tamanho declarado retornam dados incompletos como sucesso.

**Ajuste:** validar a geometria inteira e os limites da partição/dispositivo; expor capacidade no contrato `BlockDevice`; rejeitar clusters inválidos e distinguir EOC, livre, reservado e bad cluster; limitar saltos pelo total de clusters ou detectar ciclos; sinalizar truncamento da cadeia.

**Critério de aceite:** testes com dispositivo em memória para BPB inválido, cluster 0/1, bad cluster, cadeia circular, cadeia curta e LBA fora do volume. Nenhum caso deve causar I/O fora da partição, panic ou laço sem limite.

### A04 — P1 — Gravação em etapas não exige conclusão dos dados e não identifica o dono

**Evidências:** [src/fs/mod.rs](src/fs/mod.rs):43–78, [src/fs/fat32.rs](src/fs/fat32.rs):385–445, [src/screenshot.rs](src/screenshot.rs), [src/syscall.rs](src/syscall.rs), operações `SYS_SCREEN` 3–5. **Inspeção.**

`create_begin` substitui o `JOB` global existente. `finish_file` publica a cadeia FAT e a entrada de diretório sem verificar se `written >= size`. Um processo pode iniciar uma captura e chamar a conclusão sem gravar os dados; os clusters livres escolhidos podem conter conteúdo anterior do cartão. Aplicativos concorrentes também podem substituir ou concluir a operação uns dos outros. O snapshot usado como fonte não fica congelado para toda a transação.

**Ajuste:** rejeitar um novo begin enquanto houver trabalho ativo; associar a operação a um PID ou identificador; modelar estados `Writing`, `ReadyToCommit`, `Committed` e `Aborted`; proibir commit incompleto; manter a fonte da captura estável; permitir cancelamento e limpar a operação quando o proprietário sair. Tratar falhas intermediárias de atualização das FATs e do diretório explicitamente.

**Critério de aceite:** begin seguido diretamente de finish deve falhar sem publicar arquivo; dois processos não devem interferir entre si; injeção de erro em cada etapa deve resultar em estado conhecido e recuperável. A ordem atual de escrever dados antes dos metadados é útil, mas não garante atomicidade por si só.

### A05 — P2 — Instalador modifica o boot antes de validar os artefatos

**Evidências:** [scripts/sd-install.ps1](scripts/sd-install.ps1):31–44. **Inspeção.**

O script move a configuração do Linux e instala o novo `config.txt` antes de tentar copiar `out/leanos.img` e os aplicativos. Se um artefato estiver ausente ou a cópia falhar, o cartão pode ficar configurado para iniciar uma imagem ausente ou receber uma combinação incompleta de versões. O backup ajuda na recuperação manual, mas não evita essa janela de falha.

**Ajuste:** validar previamente todos os arquivos, o destino e o espaço disponível; copiar para nomes temporários e verificar hashes; publicar a configuração de boot por último; executar rollback em caso de erro e registrar a versão instalada.

**Critério de aceite:** ausência de qualquer binário deve impedir alterações no boot. Simular falha de cópia em uma pasta de teste e confirmar preservação da configuração anterior. Nenhum cartão físico foi modificado nesta análise.

### A06 — P2 — Preparação do ambiente incompleta e dependente de configuração instável

**Evidências:** [rust-toolchain.toml](rust-toolchain.toml):2–3, [.cargo/config.toml](.cargo/config.toml):11 e [scripts/build.ps1](scripts/build.ps1). **Aviso confirmado nos builds; ausência do alvo identificada por inspeção.**

O toolchain instala somente `aarch64-unknown-none-softfloat`, mas o build também exige `aarch64-unknown-none` para `nambench`. O ambiente atual já possui os componentes necessários; a promessa de preparação automática do README fica incompleta numa máquina limpa.

Além disso, `stable` não fixa uma versão e o compilador atual avisa que `strict-align` usado como `target-feature` é instável e se tornará erro em versão futura. Isso ameaça a reprodução dos benchmarks e a compilação após atualização automática.

**Ajuste:** declarar ambos os targets, fixar uma versão Rust validada e executar builds com `--locked`. Planejar uma alternativa suportada para o acesso vetorial/alinhamento; qualquer mudança deve ser medida no Pi. Preservar o alinhamento estrito necessário no kernel durante o boot.

**Critério de aceite:** build reproduzível em ambiente limpo com os dois targets, versões registradas e estratégia explícita para remover o aviso sem regressão de correção ou desempenho.

### A07 — P2 — Runner QEMU pode terminar com sucesso sem evidência de execução válida

**Evidências:** [scripts/qemu-test.ps1](scripts/qemu-test.ps1):51–54 e 81–122. **Inspeção; o cenário positivo passou nesta execução.**

Falhas de conexão ao monitor viram warnings; ausência de serial ou screenshot não provoca erro fatal no runner genérico. O script também pode encerrar à força o QEMU e continuar sem avaliar se houve boot válido. A pasta temporária fixa `leanos-qemu` e os nomes fixos de saída permitem interferência entre execuções concorrentes.

`qemu-apps-test.ps1` melhora isso com asserts sobre a serial e passou, mas cobre um roteiro específico e não estabelece a saúde de todos os modos do runner.

**Ajuste:** usar diretório temporário exclusivo por execução; separar captura e critérios de aprovação; verificar inicialização, saída do emulador e presença de artefatos; definir marcadores de sucesso/erro por cenário, inclusive para `demo_fault`; usar `try/finally` para finalizar o processo e liberar recursos.

**Critério de aceite:** QEMU ausente, boot quebrado, monitor indisponível e artefatos ausentes devem retornar erro. Execuções paralelas não devem remover arquivos umas das outras.

### A08 — P2 — Testes NAM precisam distinguir cobertura ausente de aprovação

**Evidências:** [nam/tests/inference.rs](nam/tests/inference.rs):251–274, [nam/src/format.rs](nam/src/format.rs):141–151 e [nam/src/wavenet.rs](nam/src/wavenet.rs):114–129. **Inspeção; referências reais presentes e aprovadas nesta execução.**

O teste de modelos reais continua silenciosamente quando faltam arquivos e apenas imprime uma mensagem se nada foi comparado. A comparação usa `zip`, sem exigir tamanhos iguais, podendo ignorar sufixos ou aceitar referência vazia. No host x86 o código NEON não é executado.

Os limites individuais do parser também não restringem o orçamento agregado de memória. Por exemplo, kernel 4096, dilatação `2^20` e quatro canais exigiriam cerca de 64 GiB apenas de histórico para uma camada, apesar de os campos individuais passarem nos limites. Não foi tentada essa alocação. Há ainda ausência de rejeição explícita de pesos não finitos; os metadados que permitem NaN por convenção devem ser tratados separadamente.

**Ajuste:** criar modo obrigatório para referências em CI, verificar comprimentos e valores finitos das saídas/pesos; estimar memória e custo total antes de instanciar o modelo; impor orçamento compatível com o heap do app; testar escalar versus NEON em AArch64 para blocos pequenos, restos e combinações de canais suportadas.

**Critério de aceite:** referências ausentes ou incompletas devem falhar no modo obrigatório; modelos inviáveis devem retornar erro antes da alocação; correção NEON deve ter evidência própria.

### A09 — P2 — Divergência paralela registrada precisa de caso mínimo reproduzível

**Evidências:** [PLAN.md](PLAN.md):529–534, [user/src/bin/nambench.rs](user/src/bin/nambench.rs), [src/task/mod.rs](src/task/mod.rs):224–265 e [src/arch/fp.s](src/arch/fp.s). **Pendência declarada no projeto; não reproduzida nesta análise.**

O código já salva e restaura q0–q31, FPCR e FPSR por processo, enquanto o PLAN registra diferenças de poucos bits na saída de inferência paralela e ainda solicita validação FP no Pi. Os testes do host aprovados não identificam a causa dessa diferença e não justificam atribuí-la a cache, memória ou FP sem experimento adicional.

**Ajuste:** registrar hash do modelo e da entrada, parâmetros, tamanho do bloco e primeira amostra divergente; repetir duas passagens após reset no mesmo processo; comparar escalar/NEON e execução serial/paralela; registrar FPCR/FPSR e migrações; executar o mesmo protocolo no QEMU e no Pi. Usar comparação bit a bit para repetições equivalentes e tolerância numérica justificada entre algoritmos diferentes.

**Critério de aceite:** obter um caso determinístico mínimo ou uma explicação numérica demonstrada. Condicionar a confiança na cadeia de áudio multicore a essa evidência e ao teste de contexto FP no hardware.

### A10 — P3 — Listas de aplicativos e documentação estão divergentes

**Evidências:** [src/fs/initramfs.rs](src/fs/initramfs.rs):20–21, [build.rs](build.rs), [scripts/make-sd-image.ps1](scripts/make-sd-image.ps1), [scripts/sd-install.ps1](scripts/sd-install.ps1):43, [user/Cargo.toml](user/Cargo.toml):12–15 e [PLAN.md](PLAN.md):74–80 e 540–542. **Inspeção.**

O initramfs inclui `NAMBENCH` e `TELA2`; a imagem SD de teste omite ambos e o instalador físico omite `TELA2`. O fallback para o initramfs reduz o impacto, mas mascara diferenças entre as instalações e a listagem de `/BIN`. As listas de executáveis são repetidas em vários arquivos.

Há textos que ainda dizem que FAT32 é somente leitura e que o contexto não salva FP, apesar de as implementações atuais oferecerem criação de arquivo e salvamento FP. Alguns trechos são históricos, mas não estão claramente separados do estado atual.

**Ajuste:** manter um manifesto único de binários/targets e gerar a inclusão no kernel, cópia para SD e verificações de distribuição; separar registro do menu da lista de todos os executáveis; atualizar status e identificar registros históricos; documentar limitações reais da escrita e o estado da validação FP por plataforma.

**Critério de aceite:** comparar automaticamente a lista esperada de aplicativos com cada distribuição e eliminar instruções contraditórias de preparação e execução.

## Evolução de desempenho e arquitetura

Estas sugestões são de evolução, sem classificá-las como falhas já demonstradas:

1. **Medir latência com IRQs desligadas.** O acesso SD acontece sob spinlock global; cada etapa de escrita pode chegar a 64 KiB. O escalonador também recolhe processos e libera páginas sob sua trava. Instrumentar o maior tempo dessas seções, inclusive com SD, USB e todos os cores ativos, antes de escolher entre I/O assíncrono, worker de armazenamento, filas por core ou afinidade de áudio.
2. **Priorizar pior caso para áudio.** Comparar cada duração com `N / sample_rate`; em 48 kHz e bloco 64 o prazo é aproximadamente 1,333 ms. Registrar máximo, percentis, carga simultânea e contagem de deadlines perdidos; média ou mediana isolada não comprova estabilidade.
3. **Reduzir cópias do histórico NAM após estabilizar correção.** `WaveNet::finish_block`, em `nam/src/wavenet.rs:222`, usa `copy_within` sobre o histórico. Medir buffer circular ou avanço de janela, mantendo os testes de invariância de bloco e o oráculo f64 como proteção.
4. **Fortalecer permissões do kernel.** O mapa identidade trata RAM com atributos amplos. Avaliar proteção de texto contra escrita, dados contra execução e páginas de guarda de pilhas. A migração para higher half pode continuar como evolução posterior, sem atrasar as correções de parser.
5. **Automatizar a matriz de validação.** Não há configuração de CI versionada na árvore rastreada inspecionada. Adicionar build dos três alvos, testes NAM no host, teste NEON AArch64, cenários QEMU e geração de artefatos com versão Rust, commit, features e hashes. Modelos privados devem permanecer fora da distribuição; usar fixtures sintéticas redistribuíveis para a cobertura obrigatória.

## Sequência de implementação sugerida

| Ordem | Entrega | Evidência de conclusão |
|---|---|---|
| 1 | Robustez ELF e limites de leitura/alocação — A01/A02 | Entradas malformadas e arquivos grandes falham sem interromper o kernel |
| 2 | FAT32 validado e gravação com estado/proprietário — A03/A04 | Dispositivo em memória e injeção de falhas aprovados |
| 3 | Instalação recuperável e toolchain reproduzível — A05/A06 | Ambiente limpo e falhas de instalação simuladas |
| 4 | Runner e cobertura obrigatória de testes — A07/A08 | Falhas reais resultam em código de saída não zero |
| 5 | Correção paralela e medição de latência — A09 | Caso mínimo investigado e evidência no Pi 500 |
| 6 | Manifesto de distribuição e documentação — A10 | Binários consistentes e status sem contradições |

O objetivo imediato recomendado é transformar falhas de entrada e de recursos em erros controlados. A base atual já permite executar esse trabalho incrementalmente, preservando os testes de aplicativos e os oráculos de inferência que passaram nesta revisão.
