Count the requests per song with a hash map. Then either keep a min-heap
of size k ordered by count, or put the songs into buckets by count and
read the buckets from the top until you have k.

Counting is $O(n)$; the heap adds $O(m \log k)$, the buckets $O(n)$.
