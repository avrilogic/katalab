Keep a deque of positions whose heights decrease from front to back.
Before a new height joins at the back, drop every position behind it with
a height not above it: those can never be the highest again while the
new one is in the window. Drop the front when it falls out of the
window. The front is then always the highest of the window.

Every position joins and leaves the deque once: $O(n)$ time, $O(k)$ memory.
Looking through every window again costs $O((n - k + 1) \cdot k)$, $O(n^2)$ when k
is about n / 2.
