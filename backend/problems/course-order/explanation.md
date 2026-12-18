The rules form a directed graph; an order exists exactly when it has no
cycle. Kahn's algorithm finds one: repeatedly take a workshop with no
open requirement, and remove its edges. If all workshops can be taken
this way, there is no cycle.

$O(n + \text{rules})$ time and memory. A depth-first search that looks for a
back edge works as well.
