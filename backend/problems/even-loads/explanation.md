If the total weight is odd, there is no way. Otherwise one mule must carry
exactly half, and the question is whether some crates add up to half.
Keep a table reach[s] of the sums some crates can make, starting with 0.
For each crate of weight w, mark s as reachable if s - w was, going
through s from high to low so that each crate is used at most once.

With total weight S: $O(n \cdot S)$ time, $O(S)$ memory. Trying every way to
share the crates costs $O(2^n)$.
