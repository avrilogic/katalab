The last move onto step n is either one step from n - 1 or two steps from
n - 2. So ways(n) = ways(n - 1) + ways(n - 2), with ways(0) = ways(1) = 1:
the Fibonacci numbers.

The plain recursion recomputes the same values exponentially often.
Building up from the bottom needs only the last two values: $O(n)$ time,
$O(1)$ memory.
