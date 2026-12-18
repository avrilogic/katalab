Compute the height of every subtree from the bottom up, and let a
subtree that is already uneven report -1 instead of a height. A node is
uneven if a child reported -1 or the two heights differ by more than
one; otherwise its height is one more than the taller child's.

Each node is visited once: time $O(n)$, memory for the recursion in
proportion to the height. Asking for both heights afresh at every node
works too, but costs $O(n^2)$ on a long chain.
