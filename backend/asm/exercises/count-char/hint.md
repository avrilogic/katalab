Keep the count in `rax`. Load each byte into `edx` with `movzx`, stop at
0, compare `dl` with `sil`, and add one when they are equal.
