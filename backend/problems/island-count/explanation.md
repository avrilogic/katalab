The grid is a graph: every land square is a node, joined to its land
neighbours. Scan the squares; each land square that was not visited yet
starts a new island. Visit its whole island from there with a depth- or
breadth-first search and mark every square, so that it is not counted
again.

Every square is looked at a constant number of times: $O(\text{rows} \times \text{cols})$.
Use an explicit stack or queue: a recursion may be 40,000 calls deep.
