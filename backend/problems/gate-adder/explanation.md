XOR adds two numbers bit by bit but forgets the carries; AND finds the
places where both bits are 1, and shifted one place left these are
exactly the carries. So `a ^ b` plus `(a & b) << 1` is the sum: repeat
with these two until the carry is 0. Each round moves the lowest
possible carry at least one place up, so it ends after at most 32
rounds at 32 bits (64 in a 64-bit integer).

In Python, integers have no width, so a negative number would carry
forever: keep both values to 32 bits with `& 0xFFFFFFFF` and turn a
result with bit 31 set back into a negative number at the end. In C and
C++, shift unsigned values: shifting a negative number left is
undefined there.
