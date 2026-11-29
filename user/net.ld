/* Pilha TCP/IP compartilhada (/LIB/NET): fica na janela de bibliotecas (src/shlib.rs), 576 MiB acima do
   começo do espaço de usuário, longe da /LIB/GFX (512 MiB, com o back buffer de 8 MiB no .bss). Cada
   segmento numa página própria (o kernel mapeia o código/constantes compartilhados e copia .data/.bss
   por processo). */
ENTRY(net_entry)

SECTIONS
{
    . = 0x4024000000;

    .text : ALIGN(4096) {
        KEEP(*(.text.net_entry))
        *(.text .text.*)
    }
    .rodata : ALIGN(4096) {
        *(.rodata .rodata.*)
    }
    .data : ALIGN(4096) {
        *(.data .data.*)
        *(.got .got.*)
    }
    .bss : ALIGN(4096) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /DISCARD/ : {
        *(.comment) *(.note*) *(.eh_frame*)
    }
}
