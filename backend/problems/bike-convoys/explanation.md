Sort the riders by start, the one closest to the finish first, and work
out when each would arrive alone: `(finish - start) / speed`. A rider
who would arrive no later than the convoy in front catches up and joins
it; one who would arrive later starts a new convoy, which then sets the
time for those behind. Count the new convoys. Compare the times as
fractions, `(finish - a) · speed_b` against `(finish - b) · speed_a`,
so no rounding can join or split riders.

Sorting is $O(n \log n)$, the walk $O(n)$. Simulating the ride hour by hour
is slow and needs fractions of hours anyway.
