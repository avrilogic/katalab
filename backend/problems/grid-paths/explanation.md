A free tile is reached either from the tile above or from the tile to
its left, so its number of routes is the sum of theirs; a blocked tile
has none. Fill a table row by row, starting with 1 at the start.

Time and memory $O(\text{rows} \times \text{cols})$; one row of the table is enough if you
overwrite it as you go.
