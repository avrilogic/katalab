The gain without stage `i` is the product of everything left of `i`
times the product of everything right of it. Walk once from the left
and store each running product, then walk once from the right with a
second running product: multiplied together, they give the gain without
each stage, and you keep the largest and its position.

No division is needed, so zeros cause no trouble. Time $O(n)$, memory
$O(n)$ for the left products. Multiplying all others anew for every stage
is $O(n^2)$; dividing the total by each gain fails as soon as a gain is 0.
