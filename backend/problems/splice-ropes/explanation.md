Always splice the two shortest pieces. Every rope is paid for once in
each splice its piece takes part in, so the short ones should take part
in the most splices, deep down in the tree of splices, just as in a
Huffman code. A min-heap hands out the two shortest pieces and takes the
new one back in $O(\log n)$.

n - 1 splices of $O(\log n)$ each: $O(n \log n)$ time, $O(n)$ memory. Searching
the two shortest pieces in a plain list before every splice costs $O(n^2)$.
