.section ".text.boot", "ax"
.global _start

_start:
    /* Apagar interrupciones temporalmente durante el arranque temprano */
    msr daifset, #0xf

    /* Configurar la pila (stack) usando el espacio reservado al final de la sección */
    ldr x0, =__stack_top
    mov sp, x0

    /* Limpiar la sección .bss (poner en cero) */
    ldr x1, =__bss_start
    ldr x2, =__bss_end
.bss_clear_loop:
    cmp x1, x2
    b.hs .bss_done
    str xzr, [x1], #8
    b .bss_clear_loop

.bss_done:
    /* Saltar al punto de entrada en Rust */
    bl kernel_main

/* Si kernel_main llega a retornar, detener la CPU en bucle seguro */
.halt_loop:
    wfe
    b .halt_loop

.section ".bss", "aw", %nobits
.align 16
__stack_bottom:
    .skip 0x4000       /* 16 KB de pila inicial */
__stack_top:
