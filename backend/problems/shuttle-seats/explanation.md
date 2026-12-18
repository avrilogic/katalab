The load only changes where a group gets on or off. Turn each group
into two events, +people at its boarding marker and −people where it
leaves, and sort them by marker, with the leaving first at equal
markers. Walk through them with a running load; if it ever exceeds the
capacity, the answer is no.

Sorting 2n events costs $O(n \log n)$. Since the markers are small, an
array of changes per marker works too, in $O(n + \text{markers})$. Adding up
the load at each boarding marker from scratch is $O(n^2)$.
