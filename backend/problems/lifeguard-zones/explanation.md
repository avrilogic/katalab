Answer the swimmers in order of position, not in the order given. Sort
the zones by start and the positions ascending. Before each position,
push every zone that starts at or before it into a min-heap keyed by
width. Then pop from the top while the top zone ends before the
position: such a zone ends before every later position too, so it is
never needed again. The top is now the narrowest zone that covers the
position, or the heap is empty.

Each zone is pushed and popped once: $O((n + q) \log n)$ with the sorts.
Checking every zone for every swimmer is $O(n \cdot q)$.
