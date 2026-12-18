Put all names into a trie and count at every node how many names pass
through it. Then walk each name again: the first node with count 1 ends
its shortest unique start, as no other name shares that path. If the
walk reaches the end of the name first, the whole name is needed.

Both passes cost the total length of the names, and the trie needs at
most that many nodes. Comparing every name with every other one costs
$O(n^2 \cdot \text{length})$.
