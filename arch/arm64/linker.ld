ENTRY(_start)

PHDRS
{
    text PT_LOAD FLAGS(5); /* R (4) + X (1) = 5 */
    data PT_LOAD FLAGS(6); /* R (4) + W (2) = 6 */
}

SECTIONS
{
    /* Dirección base inicial de carga para pruebas en ARM64 (QEMU virt RAM) */
    . = 0x40080000;

    __kernel_start = .;

    .text : ALIGN(16) {
        *(.text.boot)
        . = ALIGN(2048);
        *(.text.vectors)
        . = ALIGN(16);
        *(.text .text.*)
    } :text

    .rodata : ALIGN(16) {
        *(.rodata .rodata.*)
        . = ALIGN(16);
    } :text

    .data : ALIGN(16) {
        *(.data .data.*)
        *(.got .got.plt)
        . = ALIGN(16);
    } :data

    .data.mmu : ALIGN(4096) {
        *(.data.mmu)
    } :data

    .bss (NOLOAD) : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    } :data

    . = ALIGN(4096);
    __kernel_end = .;

    /DISCARD/ : {
        *(.comment)
        *(.note .note.*)
        *(.eh_frame .eh_frame.*)
        *(.ARM.exidx .ARM.extab*)
    }
}
