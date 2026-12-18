Read the shelves one after the other and the boxes form a single sorted
list of rows × cols numbers. Search that list with an ordinary binary
search; position p of it is box `p % cols` on shelf `p / cols`.

Time $O(\log(\text{rows} \cdot \text{cols}))$, extra memory $O(1)$. Two searches, first for the
shelf and then on it, cost the same. Looking at every box costs
$O(\text{rows} \cdot \text{cols})$.
