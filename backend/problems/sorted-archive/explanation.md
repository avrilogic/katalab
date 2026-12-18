Pass each node the open range its value has to lie in. The root may hold
anything; its left child must be below the root's value, its right child
above it, and every step down narrows the range from one side. A value
outside its range breaks the tree.

Keep "no bound yet" apart from a number: a sentinel such as the largest
64-bit value fails as soon as a box carries exactly that number. Walking
the tree in order and checking that the values strictly rise works as
well. Both are $O(n)$ time with memory for the height; comparing each node
only with its children is fast, but wrong.
