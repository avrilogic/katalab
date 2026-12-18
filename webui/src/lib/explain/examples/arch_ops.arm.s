op_copy:
    mov x0, x1
op_constant:
    mov x0, #5
op_load:
    ldr x0, [x1, #8]
op_store:
    str x0, [x1, #8]
op_byte:
    ldrb w0, [x1]
op_element:
    ldr x0, [x1, x2, lsl #3]
op_global:
    adrp x0, value
    add x0, x0, :lo12:value
op_add:
    add x0, x0, x1
op_subtract:
    sub x0, x0, x1
op_multiply:
    mul x0, x0, x1
op_shift:
    lsl x0, x0, #3
op_less:
    cmp x0, x1
    b.lt label
op_zero:
    cbz x0, label
op_jump:
    b label
op_call:
    bl f
op_return:
    ret
op_push:
    str x19, [sp, #-16]!
op_pop:
    ldr x19, [sp], #16
op_syscall:
    svc #0
op_end:
label:
