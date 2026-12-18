Place one queen per row. In each row try every column that no earlier
queen attacks, go to the next row, and take the queen away again
afterwards. Remember the attacked columns and both diagonal directions
(row - col and row + col) in sets or bit masks, so a check is $O(1)$.

The search is exponential, but pruning keeps n = 10 well below a second.
