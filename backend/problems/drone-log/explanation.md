Using every ticket once is an Eulerian path through the docks. Greedily
taking the smallest next dock can get stuck in a dock with no tickets
left while others are unused. Hierholzer's way fixes this: walk from the
current dock along its smallest unused ticket and push each dock on a
stack. When a dock has no tickets left, pop it onto the route. A dead end
is popped first and so ends up last; the detours that are still open are
walked when the stack comes back to them. Reverse the route at the end.

Sorting the tickets per dock costs $O(m \log m)$ for m tickets, the walk
$O(m)$; memory $O(m)$. Trying all orders with backtracking would be
exponential.
