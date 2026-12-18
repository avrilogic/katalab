Neighbouring words carry all the information: their first different
letters say which letter comes first. That gives a graph of "comes
before" edges; if a word is followed by a shorter word it begins with,
the index is impossible. An order that respects every edge is a
topological order. Kahn's way builds it: repeatedly take a letter that
no remaining letter must precede, here the smallest such letter, and
remove its edges. Letters left over form a cycle: no order fits.

Comparing neighbours costs $O(\text{total length})$, the sort at most $O(26^2)$:
linear in the input, with $O(26^2)$ memory for the edges.
