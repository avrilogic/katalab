Give every label a key that is the same for all labels of one blend:
its letters sorted, or its 26 letter counts. Put the keys into a hash
set; the number of different keys is the answer.

With labels of length up to `m`, sorting costs $O(m \log m)$ per label and
counting $O(m)$, so all of it is $O(n \cdot m)$ to $O(n \cdot m \log m)$, with memory
for the keys. Comparing every label with every other one is $O(n^2 \cdot m)$.
