Scan the squares. Every tree square that was not visited yet starts a
new grove: visit the whole grove from there with a depth- or
breadth-first search, mark each square and count it. Keep the largest
count.

Each square is pushed and looked at a constant number of times:
$O(\text{rows} \times \text{cols})$ time and memory. An explicit stack avoids a recursion
that could be 40,000 calls deep.
