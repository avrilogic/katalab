Decide the first piece, then the rest. From position i, try every end j:
if the letters from i to j read the same backwards, count the ways to cut
what follows j, and add them up. Reaching the end of the ribbon is one
finished way.

Every way is walked once, and there can be $2^{n-1}$ of them (a ribbon of
one letter repeated), each step checking a piece in $O(n)$. Remembering the
count for each start position turns this into $O(n^2)$ checks, or $O(n^2)$ in
all with a table of which pieces are palindromes.
