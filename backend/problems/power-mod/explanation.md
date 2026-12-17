Square and multiply: x^e is (x^(e/2))² for even e and x · x^(e-1) for odd
e. Walking through the bits of the exponent needs about 60 steps for
10^18, instead of 10^18 multiplications. Reduce modulo after every
multiplication; products stay below 10^18 and fit 64 bits.

O(log exponent) time.
