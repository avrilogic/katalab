Loop over the bytes with `movzx eax, byte ptr [rdi]`. If it is below
`'a'` or above `'z'` (`cmp al, 'a'`, `jb`; `cmp al, 'z'`, `ja`), skip it;
otherwise `sub al, 32` and store it back with `mov byte ptr [rdi], al`.
