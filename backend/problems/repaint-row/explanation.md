A stretch can be made one colour with at most k repaints when its length
minus the count of its most common colour is at most k. Grow a window to
the right and keep the counts of its colours and the largest count seen.
While the window needs more than k repaints, move its left end on.

The largest count may stay too high after the left end moves; that is
harmless, because only a larger count can give a longer answer. Each end
moves n times: $O(n)$ time, $O(26)$ memory. Trying every stretch costs $O(n^2)$.
