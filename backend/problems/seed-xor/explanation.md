Seeds below $10^{12}$ fit into 40 bits. Put them into a trie of bits, from
the highest bit down: every node has a child for 0 and one for 1. For a
seed, walk down and at each bit take the child with the opposite bit if
there is one, which sets that bit of the xor; otherwise follow the same
bit. A higher bit outweighs all lower ones together, so this greedy walk
finds the best partner. Query each seed against the ones inserted
before it, then insert it.

Time $O(n \cdot 40)$, memory up to $O(n \cdot 40)$ nodes. Trying all pairs costs
$O(n^2)$: 5 · $10^9$ pairs for 100,000 seeds. The nodes on one level of the
trie are just the different prefixes of that length, so a set of
prefixes per level is the same trie in another form.
