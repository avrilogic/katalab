The height of a tree is one more than the height of its taller subtree,
and an empty tree has height 0. That definition is already the program:
a recursion that asks both children and adds one.

Every node is visited once: time $O(n)$, and the recursion uses memory in
proportion to the height. A queue that walks level by level gives the
same answer without recursion.
