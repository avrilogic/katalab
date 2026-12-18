The value at row r, column c moves to row c, column n − 1 − r. You can
fill a new grid that way, or turn the picture in place in two simple
steps: mirror it across its main diagonal (swap `[r][c]` with `[c][r]`),
then reverse every row.

Every value is touched a constant number of times: $O(n^2)$ time, and $O(1)$
extra memory in place. Turning ring by ring, four values at a time,
does the same in a single pass.
