.globl low_byte
low_byte:
    movzx eax, dil      # the lowest byte, the rest zeros
    ret
