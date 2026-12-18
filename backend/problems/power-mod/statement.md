A board game uses a dial with `modulus` positions, numbered from 0. A
move multiplies the current position by `base`, around the dial, and the
game asks where you stand after `exponent` moves when you start at 1.

Write `power_mod`, which returns $\text{base}^{\text{exponent}}$ modulo `modulus`.
