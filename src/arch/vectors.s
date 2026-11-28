// =====================================================================
// vectors.s — tabela de vetores de exceção do EL1.
//
// Quando acontece uma exceção (erro, interrupção, syscall), a CPU pula
// para VBAR_EL1 + deslocamento. São 16 entradas de 128 bytes:
//
//   +0x000  EL atual, usando SP_EL0   : sync, irq, fiq, serror   (kind 0-3)
//   +0x200  EL atual, usando SP_ELx   : sync, irq, fiq, serror   (kind 4-7)
//   +0x400  EL mais baixo, AArch64    : sync, irq, fiq, serror   (kind 8-11)
//   +0x600  EL mais baixo, AArch32    : sync, irq, fiq, serror   (kind 12-15)
//
// Cada entrada salva x0/x1, põe o "kind" em x1 e pula para o código comum,
// que salva o resto num TrapFrame na pilha e chama o Rust:
//     exception_handler(frame: *mut TrapFrame, kind: u64) -> *mut TrapFrame
//
// TROCA DE CONTEXTO: o Rust devolve qual frame restaurar. Normalmente é o
// mesmo; se o escalonador decidiu trocar de thread, é o frame salvo da
// outra thread (que está na pilha de kernel dela). Basta trocar o sp.
// =====================================================================

.equ FRAME_SIZE, 36 * 8         // x0-x30, sp_el0, elr, spsr, esr, far  (288 bytes, múltiplo de 16)

.macro VECTOR kind
.balign 128
    sub     sp, sp, #FRAME_SIZE
    stp     x0, x1, [sp, #0]
    mov     x1, #\kind
    b       exception_common
.endm

.section .text
.balign 2048
.global exception_vectors
exception_vectors:
    VECTOR 0
    VECTOR 1
    VECTOR 2
    VECTOR 3
    VECTOR 4
    VECTOR 5
    VECTOR 6
    VECTOR 7
    VECTOR 8
    VECTOR 9
    VECTOR 10
    VECTOR 11
    VECTOR 12
    VECTOR 13
    VECTOR 14
    VECTOR 15

exception_common:
    stp     x2, x3, [sp, #16 * 1]
    stp     x4, x5, [sp, #16 * 2]
    stp     x6, x7, [sp, #16 * 3]
    stp     x8, x9, [sp, #16 * 4]
    stp     x10, x11, [sp, #16 * 5]
    stp     x12, x13, [sp, #16 * 6]
    stp     x14, x15, [sp, #16 * 7]
    stp     x16, x17, [sp, #16 * 8]
    stp     x18, x19, [sp, #16 * 9]
    stp     x20, x21, [sp, #16 * 10]
    stp     x22, x23, [sp, #16 * 11]
    stp     x24, x25, [sp, #16 * 12]
    stp     x26, x27, [sp, #16 * 13]
    stp     x28, x29, [sp, #16 * 14]
    str     x30, [sp, #8 * 30]

    mrs     x2, sp_el0
    mrs     x3, elr_el1             // endereço da instrução que causou a exceção
    mrs     x4, spsr_el1            // estado da CPU (flags, EL, máscaras) antes da exceção
    mrs     x5, esr_el1             // "síndrome": o MOTIVO da exceção
    mrs     x6, far_el1             // endereço que falhou (em erros de memória)
    str     x2, [sp, #8 * 31]
    stp     x3, x4, [sp, #8 * 32]
    stp     x5, x6, [sp, #8 * 34]

    mov     x0, sp                  // arg 0: &mut TrapFrame  (x1 já tem o kind)
    bl      exception_handler
    mov     sp, x0                  // frame a restaurar (talvez de outra thread)

exception_return:
    ldr     x2, [sp, #8 * 31]
    ldp     x3, x4, [sp, #8 * 32]
    msr     sp_el0, x2
    msr     elr_el1, x3
    msr     spsr_el1, x4

    ldp     x0, x1, [sp, #16 * 0]
    ldp     x2, x3, [sp, #16 * 1]
    ldp     x4, x5, [sp, #16 * 2]
    ldp     x6, x7, [sp, #16 * 3]
    ldp     x8, x9, [sp, #16 * 4]
    ldp     x10, x11, [sp, #16 * 5]
    ldp     x12, x13, [sp, #16 * 6]
    ldp     x14, x15, [sp, #16 * 7]
    ldp     x16, x17, [sp, #16 * 8]
    ldp     x18, x19, [sp, #16 * 9]
    ldp     x20, x21, [sp, #16 * 10]
    ldp     x22, x23, [sp, #16 * 11]
    ldp     x24, x25, [sp, #16 * 12]
    ldp     x26, x27, [sp, #16 * 13]
    ldp     x28, x29, [sp, #16 * 14]
    ldr     x30, [sp, #8 * 30]
    add     sp, sp, #FRAME_SIZE
    eret
