Send a lead pointer n nodes ahead, then move a second pointer along with
it. When the lead falls off the end, the second pointer stands just
before the node to remove. A dummy node before the head handles removing
the head itself.

One pass, $O(n)$ time, $O(1)$ memory.
