The cheapest network is a minimum spanning tree of the complete graph
in which every pair of posts is joined. Prim's way grows it from one
post: keep for every post outside the tree its shortest distance to the
tree, add the closest one, and lower the distances of the others with
the cable to the new post.

With an array instead of a heap that is n rounds of $O(n)$: $O(n^2)$ time and
$O(n)$ memory, which suits a dense graph of $\frac{n^2}{2}$ edges. Kruskal would
first sort all those edges: $O(n^2 \log n)$ time and $O(n^2)$ memory.
