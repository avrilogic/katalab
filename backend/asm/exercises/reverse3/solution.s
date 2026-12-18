.globl reverse3
reverse3:
    push qword ptr [rdi]
    push qword ptr [rdi + 8]
    push qword ptr [rdi + 16]
    pop qword ptr [rdi]         # the last one pushed comes out first
    pop qword ptr [rdi + 8]
    pop qword ptr [rdi + 16]
    ret
