.globl _start
_start:
    mov ebx, 1                  # syscall keeps rbx
1:
    lea eax, [rbx + '0']
    mov byte ptr [rip + line], al
    mov byte ptr [rip + line + 1], 10
    mov eax, 1                  # write(1, line, 2)
    mov edi, 1
    lea rsi, [rip + line]
    mov edx, 2
    syscall
    inc ebx
    cmp ebx, 3
    jle 1b

    mov eax, 60
    xor edi, edi
    syscall

.section .bss
line: .skip 2
