Every snippet is the start of some suffix of the strip. Insert all
suffixes into one trie: each path from the root spells a snippet, and
equal snippets share their path. So the number of trie nodes, without
the root, is the number of different snippets.

Inserting n suffixes costs O(n²) time and up to O(n²) nodes. Putting
every snippet into a hash set as a string costs O(n³), as each of the
O(n²) snippets is copied and hashed in full. Suffix automata or suffix
arrays do the same in about O(n), which is more than this course needs.
