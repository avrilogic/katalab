Look at one bit position at a time. Every code printed three times adds
0 or 3 ones there, so the number of ones, modulo 3, is the bit of the
lone code. Counting all 32 positions this way works; two variables do
it in one pass: `ones` holds the bits seen once (mod 3), `twos` those
seen twice. For each code, `ones = (ones ^ c) & ~twos`, then
`twos = (twos ^ c) & ~ones`. A third sighting clears a bit from both.

Time $O(n)$, memory $O(1)$. A hash map of counts is $O(n)$ memory; counting
each code by scanning the whole list is $O(n^2)$.
