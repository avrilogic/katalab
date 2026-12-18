Every route has one highest hut, where it may bend. For each node
compute its gain: the best score of a route that starts at the node and
only goes down, which is its own score plus the better child gain, or
nothing from the children if both gains are negative. The best route
bending at a node is its score plus both child gains, each only if
positive. One recursion returns gains and keeps the best bend seen.

Time $O(n)$, memory for the recursion in proportion to the height. Trying
every pair of huts as the two ends costs $O(n^2)$ routes or worse. Start the
best with the root's score, not with 0: when all scores are negative the
answer is negative too.
