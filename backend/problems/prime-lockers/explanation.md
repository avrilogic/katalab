Use the sieve of Eratosthenes: mark every number below n as a candidate,
then for each p that is still marked, starting at 2, cross out p · p,
p · p + p and so on. Smaller multiples of p were already crossed out by
a smaller factor, and p can stop at $\sqrt{n}$. What stays marked is prime.

Time $O(n \log \log n)$, memory $O(n)$. Testing each number by trial division
up to its square root costs about $O(n \sqrt{n})$, far too much for millions.
