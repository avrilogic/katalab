Kruskal's algorithm: sort the offers by cost and take each one that links
two villages not yet connected. A union-find structure answers "already
connected?" in nearly constant time. With n - 1 cables taken, all are
connected.

Sorting dominates: $O(E \log E)$.
