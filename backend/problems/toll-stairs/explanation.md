Let cost(i) be the cheapest way to stand on step i: its toll plus the
cheaper of the two places a stride can come from,
cost(i) = toll(i) + min(cost(i - 1), cost(i - 2)), where the path below
costs 0. The plateau is reached from one of the last two steps, so the
answer is the smaller of their costs.

Only the last two costs are needed: $O(n)$ time, $O(1)$ memory. Trying every
route instead costs about $1.6^n$, as the routes grow like Fibonacci numbers.
