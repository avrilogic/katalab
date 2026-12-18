For each parcel j, the partner it needs weighs limit - weights[j]. A hash
map from weight to the first position where it was seen answers in
constant time whether such a partner lies to the left. Check before you
insert, so a parcel is never paired with itself.

One pass: $O(n)$ time, $O(n)$ memory. Trying all pairs takes $O(n^2)$.
