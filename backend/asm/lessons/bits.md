A register is 64 bits, and many instructions work on them as bits:
`shl` and `shr` shift left and right, `sar` shifts right and keeps the sign,
`and`, `or`, `xor` and `not` work bit by bit.

```asm
shl rax, 3      # rax * 8
and eax, 0xff   # keep the lowest byte
```

Shifting is how the processor multiplies and divides by powers of two,
and masks are how it picks out parts of a number.
