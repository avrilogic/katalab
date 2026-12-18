Walk the tree level by level with a queue: take all nodes of the current
level, add up their values, and collect their children as the next
level. This is breadth-first search.

Every node is handled once: $O(n)$ time, memory for the widest level.
