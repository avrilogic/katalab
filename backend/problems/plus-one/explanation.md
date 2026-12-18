Add one at the right end and carry while a digit becomes 10. Only a run
of trailing nines changes; if the carry runs off the left end, the answer
is 1 followed by zeros.

$O(n)$ time. The digits may be far too many for any integer type, so do it
digit by digit.
