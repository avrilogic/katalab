A city archive finds its boxes through a search tree: every box in the
left part below a box must carry a smaller number, every box in the right
part a larger one. That holds for the whole part, not only for the two
boxes right below. An intern rebuilt the index overnight, and the head
archivist wants to know whether it can still be trusted. The box numbers
reach right up to the limits of a 64-bit integer.

Write `in_order`, which tells whether the tree is a valid search tree.
Two boxes with the same number make it invalid; an empty tree is valid.
