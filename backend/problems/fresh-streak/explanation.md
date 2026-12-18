Keep a window [start, i] without repeats and slide its right end over the
text. For each character remember where it was seen last. If it was seen
inside the window, the window must start right after that place. The
answer is the widest window you have seen.

Every character enters and leaves the window once: time $O(n)$, extra
memory $O(\text{alphabet})$.
