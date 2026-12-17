.section ".text.vectors", "ax"
.align 11

.global vectors
.global init_exception_vectors

.extern arm64_exception_handler

/*
 * En AArch64, cada entrada de la tabla de vectores ocupa 0x80 bytes (128 bytes)
 * y toda la tabla debe estar alineada a 2048 bytes (2^11).
 */
.macro VENTRY label
    .align 7
    b \label
.endm

vectors:
    /* Current EL with SP0 */
    VENTRY unhandled_sync_el0
    VENTRY unhandled_irq_el0
    VENTRY unhandled_fiq_el0
    VENTRY unhandled_serror_el0

    /* Current EL with SPx */
    VENTRY sync_current_el_spx
    VENTRY irq_current_el_spx
    VENTRY fiq_current_el_spx
    VENTRY serror_current_el_spx

    /* Lower EL using AArch64 */
    VENTRY unhandled_sync_lower64
    VENTRY unhandled_irq_lower64
    VENTRY unhandled_fiq_lower64
    VENTRY unhandled_serror_lower64

    /* Lower EL using AArch32 */
    VENTRY unhandled_sync_lower32
    VENTRY unhandled_irq_lower32
    VENTRY unhandled_fiq_lower32
    VENTRY unhandled_serror_lower32

.align 2

/* Guarda registros GPR y estado EL1, y llama a arm64_exception_handler(kind, esr, elr) */
.macro EXCEPTION_ENTRY kind
    sub sp, sp, #272
    stp x0,  x1,  [sp, #0]
    stp x2,  x3,  [sp, #16]
    stp x4,  x5,  [sp, #32]
    stp x6,  x7,  [sp, #48]
    stp x8,  x9,  [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    str x30, [sp, #240]

    mrs x9,  elr_el1
    mrs x10, spsr_el1
    stp x9,  x10, [sp, #248]

    mov x0, #\kind
    mrs x1, esr_el1
    mov x2, x9
    bl arm64_exception_handler

    ldp x9,  x10, [sp, #248]
    msr elr_el1,  x9
    msr spsr_el1, x10

    ldr x30, [sp, #240]
    ldp x28, x29, [sp, #224]
    ldp x26, x27, [sp, #208]
    ldp x24, x25, [sp, #192]
    ldp x22, x23, [sp, #176]
    ldp x20, x21, [sp, #160]
    ldp x18, x19, [sp, #144]
    ldp x16, x17, [sp, #128]
    ldp x14, x15, [sp, #112]
    ldp x12, x13, [sp, #96]
    ldp x10, x11, [sp, #80]
    ldp x8,  x9,  [sp, #64]
    ldp x6,  x7,  [sp, #48]
    ldp x4,  x5,  [sp, #32]
    ldp x2,  x3,  [sp, #16]
    ldp x0,  x1,  [sp, #0]
    add sp, sp, #272
    eret
.endm

sync_current_el_spx:
    EXCEPTION_ENTRY 1

irq_current_el_spx:
    EXCEPTION_ENTRY 2

fiq_current_el_spx:
    EXCEPTION_ENTRY 3

serror_current_el_spx:
    EXCEPTION_ENTRY 4

unhandled_sync_el0:
    EXCEPTION_ENTRY 11

unhandled_irq_el0:
    EXCEPTION_ENTRY 12

unhandled_fiq_el0:
    EXCEPTION_ENTRY 13

unhandled_serror_el0:
    EXCEPTION_ENTRY 14

unhandled_sync_lower64:
    EXCEPTION_ENTRY 21

unhandled_irq_lower64:
    EXCEPTION_ENTRY 22

unhandled_fiq_lower64:
    EXCEPTION_ENTRY 23

unhandled_serror_lower64:
    EXCEPTION_ENTRY 24

unhandled_sync_lower32:
    EXCEPTION_ENTRY 31

unhandled_irq_lower32:
    EXCEPTION_ENTRY 32

unhandled_fiq_lower32:
    EXCEPTION_ENTRY 33

unhandled_serror_lower32:
    EXCEPTION_ENTRY 34

/*
 * Instala 'vectors' en VBAR_EL1 si estamos en EL1.
 * Si estamos en EL2, baja limpiamente a EL1 antes de escribir VBAR_EL1.
 * Habilita FP/SIMD en CPACR_EL1 para evitar Undefined Instruction en EL1.
 */
init_exception_vectors:
    mrs x0, CurrentEL
    lsr x0, x0, #2
    and x0, x0, #3
    cmp x0, #2
    b.ne .Lset_vbar_el1

    /* Configurar EL1 como AArch64 desde EL2 */
    mov x0, #(1 << 31)          /* RW = 1 (EL1 en AArch64) */
    msr hcr_el2, x0

    mov x0, #0x3c5              /* DAIF enmascarados + EL1h */
    msr spsr_el2, x0

    adr x0, .Lfrom_el2_to_el1
    msr elr_el2, x0
    dsb sy
    isb
    eret

.Lfrom_el2_to_el1:
    /* Inicializar SP_EL1 con el SP actual */
    mov x0, sp
    msr sp_el1, x0
    isb

.Lset_vbar_el1:
    mrs x0, cpacr_el1
    orr x0, x0, #(3 << 20)      /* FPEN = 0b11: habilitar FP/SIMD en EL1 y EL0 */
    msr cpacr_el1, x0
    dsb sy
    isb

    ldr x0, =vectors
    msr vbar_el1, x0
    dsb sy
    isb
    ret
