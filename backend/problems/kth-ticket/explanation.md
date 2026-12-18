Walking a search tree in order (left part, node, right part) visits the
numbers from the smallest up. Do it with an explicit stack: go left as
far as possible, pushing every node; then pop one, count it, and go on
with its right child. The k-th node popped is the answer.

Time $O(h + k)$ for a tree of height h, memory $O(h)$. Collecting all
numbers and sorting them costs $O(n \log n)$ and $O(n)$ memory; storing the
size of every subtree would answer each question in $O(h)$.
