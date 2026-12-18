A table in memory replaces a chain of comparisons: a value becomes an
index. A table of addresses even replaces the jumps: `jmp [rcx + rax*8]`
jumps to the address stored there, which is how a C `switch` often ends
up.

Calls go both ways: assembly can call C, and C can hand assembly the
address of a function to call: `call r12` calls the function whose address
is in `r12`.
