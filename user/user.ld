/* Programas de usuário vivem no GiB que começa em 0x40_0000_0000 (USER_BASE no kernel). */
ENTRY(_start)

SECTIONS
{
    . = 0x4000000000;

    .text : ALIGN(4096) {
        KEEP(*(.text.start))
        *(.text .text.*)
    }
    .rodata : ALIGN(4096) {
        *(.rodata .rodata.*)
    }
    .data : ALIGN(4096) {
        *(.data .data.*)
        *(.got .got.*)
    }
    /* Página própria: dados graváveis nunca dividem página com .rodata. */
    .bss : ALIGN(4096) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /DISCARD/ : {
        *(.comment) *(.note*) *(.eh_frame*)
    }
}
