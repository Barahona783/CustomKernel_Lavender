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

    .text : ALIGN(4096) {
        *(.text.boot)
        *(.text.vectors)
        *(.text .text.*)
    } :text

    .rodata : ALIGN(4096) {
        . = ALIGN(16);
        *(.rodata .rodata.*)
    } :text

    .data : ALIGN(4096) {
        . = ALIGN(16);
        *(.data .data.*)
    } :data

    .bss (NOLOAD) : ALIGN(4096) {
        . = ALIGN(16);
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    } :data

    . = ALIGN(4096);
    __kernel_end = .;
}
