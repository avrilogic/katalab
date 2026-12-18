All mouldy peaches start spreading at the same time, so start a
breadth-first search from all of them at once. The time a fresh peach is
reached is its distance to the nearest mouldy one; the answer is the
largest distance, or -1 if a fresh peach stays unreached.

Every spot enters the queue at most once: $O(\text{rows} \cdot \text{cols})$.
