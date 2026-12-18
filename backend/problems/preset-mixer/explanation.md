A merge never lowers a level. So a preset that is louder than the goal
in any level can never be part of the mix: throw it away. Merging all the
others gives the loudest result that does not overshoot; it reaches the
goal if, for each of the three levels, some kept preset has exactly the
goal's value there. Merging more presets than needed does no harm, as
none of the kept ones goes above the goal.

One pass: $O(n)$ time, $O(1)$ memory. Trying every set of presets would cost
$O(2^n)$.
