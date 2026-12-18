A trie stores the words letter by letter: each node is one prefix, its
children are the letters that may follow. While inserting a word, add one
to the counter of every node you pass. Then the answer for a prefix is
the counter of its node, or 0 if the walk falls off the trie.

Inserting costs $O(\text{length})$ per word, each query $O(\text{length})$: no comparison
with all words is needed.
