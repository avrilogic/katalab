`lea rcx, [rdi - 1]`, `test rcx, rdi`: zero for a power of two, and
`sete al` turns that into 1. Check 0 first: it is no power of two.
