A rehearsal studio keeps its calendar as blocks `[start, end]` in
minutes after opening. The blocks are sorted by start, and no two of
them overlap or touch. A band now books one more block, `booking`.
Wherever it overlaps or touches existing blocks (one ends at 90, the
other starts at 90), they melt into a single block.

Write `add_booking`, which returns the calendar with the booking in it,
again sorted and without overlaps.
