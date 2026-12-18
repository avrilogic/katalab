Comparing every number with every other one works, but takes about $\frac{n^2}{2}$
comparisons. Remember instead what you have already seen: a hash set
answers "have I seen this?" in constant time on average. Walk through the
list once; if the number is already in the set, there is a repeat,
otherwise add it.

Time $O(n)$, extra memory $O(n)$. Sorting a copy and comparing neighbours
also works in $O(n \log n)$ with less memory.
