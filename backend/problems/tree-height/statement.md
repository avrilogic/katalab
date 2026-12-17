A genealogy club records ancestors as a binary tree: a person, then up to
two parents, then their parents, and so on. For a poster they need to
know how many generations the tallest branch spans.

Write `tree_height`, which returns the number of people on the longest
path from the root down to a person without known parents. An empty tree
has height 0.

On the page a tree is written level by level, `null` for a missing
person: `[5, 3, 8, null, 4]` is 5 with the children 3 and 8, and 3 has
only a right child, 4.
