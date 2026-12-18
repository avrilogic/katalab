Keep as many bookings as possible: sort them by end time and walk
through; keep a booking whenever it starts after (or when) the last kept
one ends. Ending early leaves the most room for the rest, so this greedy
choice keeps the maximum. The answer is all minus kept.

Sorting dominates: $O(n \log n)$.
