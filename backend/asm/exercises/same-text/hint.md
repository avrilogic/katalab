At each index load a byte of each (`movzx eax, byte ptr [rdi + rcx]`,
`movzx edx, byte ptr [rsi + rcx]`). Different: answer 0. Equal and 0: both
end here, answer 1. Otherwise go on.
