Take the digits off the end with `x % 10` and `x / 10`, and append each
to the result with `result * 10 + digit`. Zeros at the end of `x` turn
into leading zeros and vanish by themselves. Work on the absolute
value and put the sign back at the end, then check the range.

With 64-bit integers the result always fits and the check is one
comparison. A machine with only 32 bits must check before each step:
`result * 10 + digit` overflows exactly when `result` is above
$\frac{2^{31} - 1}{10}$, or equal to it and the digit too large. Time $O(\text{digits})$.
