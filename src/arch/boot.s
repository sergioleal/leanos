// =====================================================================
// boot.s — primeiras instruções executadas pela CPU.
//
// Estado ao entrar (Pi 500): core 0, EL2, MMU e caches desligados,
// x0 = endereço do device tree (DTB). Os outros cores estão presos
// no firmware até o kernel pedir (fase 5). No QEMU pode entrar em EL2
// ou EL3; tratamos todos.
// =====================================================================

// ---------------------------------------------------------------------
// Desce de EL3/EL2 para EL1 (o nível do kernel). Usa só x9.
// ---------------------------------------------------------------------
.macro DROP_TO_EL1
    mrs     x9, CurrentEL
    lsr     x9, x9, #2
    and     x9, x9, #3
    cmp     x9, #3
    b.eq    3f
    cmp     x9, #2
    b.eq    2f
    b       1f

3:  // EL3 -> EL2 (só acontece em alguns modos do QEMU)
    mov     x9, #0x401              // SCR_EL3: RW=1 (EL2 é AArch64), NS=1 (mundo não-seguro)
    msr     scr_el3, x9
    mov     x9, #0x3c9              // SPSR: modo EL2h, interrupções (DAIF) mascaradas
    msr     spsr_el3, x9
    adr     x9, 2f
    msr     elr_el3, x9
    eret

2:  // EL2 -> EL1. EL2 é para hypervisors, que não queremos.
    mov     x9, #(1 << 31)          // HCR_EL2.RW=1: EL1 roda em AArch64
    msr     hcr_el2, x9
    mov     x9, #0x33ff             // CPTR_EL2: não intercepta FP/SIMD
    msr     cptr_el2, x9
    msr     hstr_el2, xzr
    mrs     x9, cnthctl_el2         // EL1 pode ler o contador e usar o timer físico
    orr     x9, x9, #3
    msr     cnthctl_el2, x9
    msr     cntvoff_el2, xzr
    movz    x9, #0x0800             // SCTLR_EL1 = 0x30D00800: valor "limpo",
    movk    x9, #0x30d0, lsl #16    //   MMU e caches desligados, little-endian
    msr     sctlr_el1, x9
    mov     x9, #0x3c5              // SPSR: modo EL1h, DAIF mascaradas
    msr     spsr_el2, x9
    adr     x9, 1f
    msr     elr_el2, x9
    eret                            // "retorna" para EL1, no rótulo 1

1:  // Agora em EL1.
    mov     x9, #(3 << 20)          // CPACR_EL1.FPEN=11: não gera exceção se algo usar FP
    msr     cpacr_el1, x9
    mov     x9, #3                  // CNTKCTL_EL1.EL0PCTEN|EL0VCTEN: programas de usuário leem o contador
    msr     cntkctl_el1, x9         // (o nambench mede ciclos sem syscall)
    isb
.endm

// Número do core em x0. No Cortex-A76 (MPIDR.MT=1) fica em Aff1 (bits 8-15);
// no A72 do QEMU, em Aff0 (bits 0-7).
.macro CORE_ID
    mrs     x0, mpidr_el1
    tst     x0, #(1 << 24)
    ubfx    x1, x0, #8, #8
    and     x0, x0, #0xff
    csel    x0, x1, x0, ne
.endm

.section .text.boot, "ax"
.global _start

_start:
    mov     x19, x0                 // guarda o ponteiro do DTB (x19 sobrevive a tudo abaixo)
    mrs     x20, CurrentEL          // guarda o EL de entrada, só para mostrar na tela
    lsr     x20, x20, #2

    // --- 1. Só o core 0 continua por aqui ----------------------------
    CORE_ID
    cbz     x0, .Lprimary
.Lpark:
    wfe                             // dorme para sempre
    b       .Lpark

.Lprimary:
    // --- 2. Nível de exceção ------------------------------------------
    DROP_TO_EL1

    // --- 3. Pilha e BSS -----------------------------------------------
    adrp    x0, __stack_top
    add     x0, x0, :lo12:__stack_top
    mov     sp, x0

    adrp    x0, __bss_start         // zera o .bss (variáveis globais começam em 0)
    add     x0, x0, :lo12:__bss_start
    adrp    x1, __bss_end
    add     x1, x1, :lo12:__bss_end
.Lbss_loop:
    cmp     x0, x1
    b.hs    .Lbss_done
    str     xzr, [x0], #8
    b       .Lbss_loop
.Lbss_done:

    // --- 4. Pula para o Rust: kernel_main(dtb, boot_el) --------------
    mov     x0, x19
    mov     x1, x20
    bl      kernel_main
    b       .Lpark                  // kernel_main nunca retorna, mas por garantia

// =====================================================================
// Entrada dos cores 1-3 (fase 5). O core 0 escreve este endereço na
// spin table (QEMU) ou passa para o firmware via PSCI (Pi 500), depois
// de preencher SECONDARY_STACKS[core] com o topo de uma pilha.
// =====================================================================
.section .text
.global secondary_start
secondary_start:
    DROP_TO_EL1
    CORE_ID
    adrp    x1, SECONDARY_STACKS
    add     x1, x1, :lo12:SECONDARY_STACKS
    ldr     x2, [x1, x0, lsl #3]
    cbz     x2, .Lpark              // sem pilha? não deveria acontecer
    mov     sp, x2
    bl      secondary_main          // secondary_main(core)
    b       .Lpark
