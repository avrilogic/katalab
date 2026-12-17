Put all stems into a trie and mark where a stem ends. For each word, walk
down the trie letter by letter; the first marked node is the shortest
stem. If the walk falls off the trie first, keep the word.

Building costs the total length of the stems; each word costs at most its
length.
