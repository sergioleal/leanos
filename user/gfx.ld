/* Biblioteca gráfica compartilhada (/LIB/GFX): fica na janela de bibliotecas, 512 MiB acima do
   começo do espaço de usuário (WINDOW_START em src/shlib.rs). Cada segmento numa página própria
   (o kernel mapeia o código/constantes compartilhados e copia .data/.bss por processo). */
ENTRY(gfx_entry)

SECTIONS
{
    . = 0x4020000000;

    .text : ALIGN(4096) {
        KEEP(*(.text.gfx_entry))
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
