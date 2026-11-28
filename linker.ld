/*
 * Mapa de memória do kernel.
 * KERNEL_BASE é definido pelo build.rs conforme a placa:
 *   Pi 500 e QEMU raspi4b: 0x80000 (kernel_address no config.txt)
 *   QEMU virt: 0x40080000 (a RAM começa em 0x4000_0000)
 * Com mapeamento identidade, endereço virtual == físico.
 */
ENTRY(_start)

SECTIONS
{
    . = KERNEL_BASE;
    __kernel_start = .;

    .text : {
        KEEP(*(.text.boot))      /* _start precisa ser o primeiro byte da imagem */
        *(.text .text.*)
    }

    .rodata : ALIGN(16) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(16) {
        *(.data .data.*)
        *(.got .got.*)
    }

    /* Zerado pelo boot.s; não ocupa espaço no .img. */
    .bss (NOLOAD) : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    }

    /* Pilha de 64 KiB do core 0 (cresce para baixo a partir de __stack_top). */
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x10000;
        __stack_top = .;
    }

    __kernel_end = .;

    /DISCARD/ : {
        *(.comment) *(.note*) *(.eh_frame*)
    }
}
