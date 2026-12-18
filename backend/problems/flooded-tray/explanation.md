First find, then flood: if you set zeros while you scan, the new zeros
look like bursts and flood too much. Note the rows and columns that
contain a 0, then clear them. Two sets of indices cost $O(\text{rows} + \text{cols})$
extra memory.

To need only $O(1)$, keep the marks in the tray itself: the first cell
of a row says whether that row is flooded, the first cell of a column
the same for the column. Two flags remember whether the first row and
the first column themselves had a 0; clear them last. Time is
$O(\text{rows} \times \text{cols})$ either way.
