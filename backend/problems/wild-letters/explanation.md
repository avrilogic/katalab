Put the words into a trie and mark the nodes where a word ends. A
pattern is followed through the trie letter by letter; at a dot, try
every child of the current node, depth first, until one of them leads to
a word end exactly where the pattern ends.

Building costs the total length of the words. A pattern without dots
costs its length; each dot can multiply the branches by up to 26, which
is why the number of dots is small. Comparing every pattern with every
word costs words × patterns × length, far more for long lists.
