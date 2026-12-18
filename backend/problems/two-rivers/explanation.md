Asking every square where its water can go means a search per square,
$O((\text{rows} \times \text{cols})^2)$. Turn it around: start at the river. Every square on
the north or west edge reaches the Wend; from a square that reaches it,
so does every neighbour that is at least as high, as water could run
down from there. One breadth- or depth-first search from all Wend edge
squares marks the squares that reach the Wend, a second one from the
south and east edges those that reach the Ost. Count the squares marked
twice.

Two searches: $O(\text{rows} \times \text{cols})$ time and memory.
