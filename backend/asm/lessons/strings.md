A string is bytes in memory, one after another, ending with a byte 0.
Bytes are loaded with `movzx eax, byte ptr [rdi]` and stored with
`mov byte ptr [rdi], al`. The registers have byte-sized parts for that:
`al`, `cl`, `dl`, `sil`, `dil`, `r8b` and so on.

Characters are numbers: `'a'` is 97, `'A'` is 65. GNU as reads `'a'`
as that number.
