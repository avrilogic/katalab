The words are nodes of a graph, joined when they differ in one letter;
the fewest moves are a shortest path, so search breadth-first from the
start, level by level. To find the neighbours of a word, do not compare
it with every word in the list: change each position to each of the 26
letters and look the result up in a hash set. Remove a word from the set
when it is reached, so that it is visited once.

With n words of length L that is $O(n \cdot L \cdot 26)$ lookups, each costing
$O(L)$ to hash: $O(n \cdot L^2 \cdot 26)$. Comparing all pairs instead costs
$O(n^2 \cdot L)$.
