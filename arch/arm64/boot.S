.section ".text.boot", "ax"
.global _start

.equ UART0_DR, 0x09000000

_start:
    msr daifset, #0xf

    ldr x10, =UART0_DR
    mov w11, #'A'
    str w11, [x10]
    dsb sy

    mrs x0, CurrentEL
    lsr x0, x0, #2
    and x0, x0, #0x3
    cmp x0, #2
    b.ne .at_el1_or_lower

    mov w11, #'2'
    str w11, [x10]
    dsb sy

    ldr x0, =__stack_top
    msr sp_el1, x0
    mov x1, #(1 << 31)
    msr hcr_el2, x1
    adr x1, .at_el1_or_lower
    msr elr_el2, x1
    mov x1, #0x3c5
    msr spsr_el2, x1
    isb
    eret

.at_el1_or_lower:
    ldr x10, =UART0_DR
    mov w11, #'1'
    str w11, [x10]
    dsb sy

    ldr x0, =__stack_top
    mov sp, x0

    mrs x0, sctlr_el1
    bic x0, x0, #(1 << 1)
    msr sctlr_el1, x0
    isb

    ldr x1, =__bss_start
    ldr x2, =__bss_end
.bss_clear_loop:
    cmp x1, x2
    b.hs .bss_done
    add x3, x1, #8
    cmp x3, x2
    b.hi .bss_byte_loop
    str xzr, [x1], #8
    b .bss_clear_loop

.bss_byte_loop:
    cmp x1, x2
    b.hs .bss_done
    strb wzr, [x1], #1
    b .bss_byte_loop

.bss_done:
    ldr x10, =UART0_DR
    mov w11, #'B'
    str w11, [x10]
    dsb sy

    bl kernel_main

.halt_loop:
    wfe
    b .halt_loop

.section ".bss", "aw", %nobits
.align 16
__stack_bottom:
    .skip 0x4000
__stack_top:
