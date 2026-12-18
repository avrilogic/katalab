First sink everything that touches the edge: start a flood fill from
every rock square on the border and mark its whole islet. Then scan the
grid; each rock square that is still unmarked starts an inner islet.
Count it and mark it with another flood fill.

Every square is visited a constant number of times: $O(\text{rows} \times \text{cols})$ time
and memory. Checking for each islet whether it touches the edge while
filling it works just as well.
