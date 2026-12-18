If the total charge is less than the total drain, no start works. If it
is enough, one start works, and it can be found in one pass: drive from
station 0 and whenever the battery would go below zero at station i, no
station up to i can be the start, so try i + 1 with an empty battery.

$O(n)$ time, $O(1)$ memory, instead of trying every start in $O(n^2)$.
