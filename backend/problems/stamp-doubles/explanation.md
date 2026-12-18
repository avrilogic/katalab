Because the list is sorted, equal numbers stand next to each other. Walk
along with one pointer: while the next node has the same number as the
current one, unlink it (in C `free` it, in C++ `delete` it, in Rust it is
dropped when its box goes); otherwise step on.

Every node is looked at once: $O(n)$ time, $O(1)$ extra memory. A set of the
numbers seen would also work on an unsorted list, at $O(n)$ memory.
