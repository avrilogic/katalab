Above stack `i` stands `min(highest left, highest right) - stacks[i]`
water, if that is positive. Walk with two pointers from both ends and
keep the highest stack seen from each side. Move the side whose highest
is lower: for that side, the other side certainly holds something at
least as high, so its own highest decides the water level there.

One pass: $O(n)$ time, $O(1)$ memory. Arrays of the highest to the left and
to the right also give $O(n)$, with $O(n)$ memory. Looking for both highest
stacks anew at every position is $O(n^2)$.
