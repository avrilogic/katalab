Union-find: every walker starts as its own circle, with itself as
leader. For each link, find the leaders of both ends (follow the leader
pointers to the top, shortening the path on the way); if they differ,
join the two circles and count one circle less.

With path compression and union by size each step is nearly $O(1)$:
$O(n + m)$ for m links, $O(n)$ memory. A depth- or breadth-first search from
every walker not yet visited counts the same in $O(n + m)$, with the links
turned into neighbour lists first.
