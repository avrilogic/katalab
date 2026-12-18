Compare the middle of the search range with its right end. If the middle
is larger, the drop lies to the right of the middle, and so does the
cheapest plate. Otherwise the part from the middle to the end rises, and
the cheapest plate is the middle or lies left of it. Halve the range
until one plate is left.

Comparing with the right end, not the left, also works when the list is
not turned at all. Time $O(\log n)$, extra memory $O(1)$. Looking at every
price costs $O(n)$.
