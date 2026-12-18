Keep the counter in `rbx`: `syscall` changes `rcx` and `r11`, and `rax`
holds its result. In the loop: `lea eax, [rbx + '0']`, `mov byte ptr [rip +
line], al`, `mov byte ptr [rip + line + 1], 10`, then `write(1, line, 2)`.
