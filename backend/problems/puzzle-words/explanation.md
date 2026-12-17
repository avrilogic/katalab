Put all words into a trie. Then start a depth-first search at every
square and walk the grid and the trie together: a step to a neighbour is
only taken if the trie has a child for its letter, so the search stops as
soon as no word continues that way. Every trie node reached is a prefix
that occurs in the grid; a word is hidden exactly when its last node is
reached. Mark squares while they are on the path and unmark them on the
way back.

Searching every word on its own repeats the same paths for words that
share a start. With the trie, the work is bounded by the squares times
the paths of at most the longest word's length that the trie allows,
and memory is the total length of the words.
