op_copy:
    mv a0, a1
op_constant:
    li a0, 5
op_load:
    ld a0, 8(a1)
op_store:
    sd a0, 8(a1)
op_byte:
    lbu a0, 0(a1)
op_element:
    slli t0, a2, 3
    add t0, a1, t0
    ld a0, 0(t0)
op_global:
    la a0, value
op_add:
    add a0, a0, a1
op_subtract:
    sub a0, a0, a1
op_multiply:
    mul a0, a0, a1
op_shift:
    slli a0, a0, 3
op_less:
    blt a0, a1, label
op_zero:
    beqz a0, label
op_jump:
    j label
op_call:
    call f
op_return:
    ret
op_push:
    addi sp, sp, -16
    sd s1, 0(sp)
op_pop:
    ld s1, 0(sp)
    addi sp, sp, 16
op_syscall:
    ecall
op_end:
label:
