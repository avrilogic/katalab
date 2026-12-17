In the electronics lab, students build an adder for 32-bit signed
numbers from loose logic gates: AND, OR, XOR, NOT and wires that move
every bit one place to the left. There is no adder chip on the table.
Negative numbers are stored in two's complement, as in every processor.

Write `gate_add`, which returns `a + b` the way their circuit computes
it: with bit operations and shifts only, without `+`, `-` or any
library function that adds.
