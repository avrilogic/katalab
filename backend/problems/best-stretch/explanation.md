Walk through the days and keep the best total of a stretch that ends
today. Either today continues yesterday's best stretch, or a stretch
that starts today is better: cur = max(today, cur + today). The answer is
the largest cur seen.

One pass, $O(n)$ time, $O(1)$ memory. The greedy choice is safe: a stretch
with a negative total before today can only make today's total worse.
