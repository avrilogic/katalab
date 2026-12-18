Boyer-Moore voting: keep a candidate and a counter. A ballot for the
candidate raises the counter, any other lowers it, and at 0 the next
ballot becomes the new candidate. A trail with more than half the
ballots cannot be cancelled out by all the others, so it is the
candidate at the end. Then count the candidate once more to see whether
it really has more than half.

Two passes, $O(n)$ time and $O(1)$ memory. A hash map of counts also takes
$O(n)$, but $O(n)$ memory; counting every ballot's trail anew is $O(n^2)$.
