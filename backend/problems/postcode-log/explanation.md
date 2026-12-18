In a sorted log equal codes stand next to each other. Keep a write
position behind a read position: a code that differs from the last one
written is new, so write it and move the write position on; a repeat is
skipped. In a language with fixed arrays this works in place, and the
first `k` places hold the answer.

One pass, $O(n)$ time, $O(1)$ memory besides the answer. A hash set also
finds the distinct codes, but needs $O(n)$ memory and loses the order.
