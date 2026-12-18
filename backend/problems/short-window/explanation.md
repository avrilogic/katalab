Because all numbers are positive, a window's sum only grows when it
widens. Widen the window to the right until it reaches the target, then
shrink it from the left as long as it still does, noting each length.

Both ends only move forward: $O(n)$ time, $O(1)$ memory.
