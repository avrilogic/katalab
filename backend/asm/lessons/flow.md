After `cmp a, b` the processor remembers in its **flags** how `a - b` came
out: zero (ZF), negative (SF), with a borrow (CF), overflowing (OF).
Conditional jumps read them:

| after `cmp a, b` | signed | unsigned |
|---|---|---|
| a = b | `je` | `je` |
| a < b | `jl` | `jb` |
| a > b | `jg` | `ja` |

There are no `if` and no `while`: a loop is a jump back to a label, and the
condition decides whether it is taken.
