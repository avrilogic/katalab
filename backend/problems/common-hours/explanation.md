Walk both lists at once with one pointer each. Two blocks overlap from
the later start to the earlier end; if that stretch is not empty, add
its length. Then move on from the block that ends first: it cannot
overlap anything further in the other list, while the other block
still might.

Every step moves one pointer: $O(n + m)$ time, $O(1)$ memory. Comparing
every block with every other one is $O(n \cdot m)$.
