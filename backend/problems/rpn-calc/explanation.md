Read the tokens left to right. A number goes onto a stack. An operator
takes the two numbers on top, the second-to-top being its left side,
and pushes the result. At the end the stack holds the answer.

$O(n)$ time and memory. Watch the order of operands for - and /, and that
some languages round integer division down instead of towards zero.
