The rooms needed are the most bookings running at the same moment. Turn
every booking into two events, +1 at its start and -1 at its end, sort
them by time with ends before starts at the same time, and sweep: the
highest running total is the answer.

Sorting dominates: $O(n \log n)$. A min-heap of end times gives the same
result.
