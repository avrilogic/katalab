Keep for every row, column and box the digits it already has, as bits of
a number. Then pick an empty cell, try each digit that none of its three
groups has, go on with the next cell, and undo the digit when that leads
nowhere. Taking the cell with the fewest possible digits first keeps the
tree of choices small: a cell with one candidate is filled without
guessing, and a cell with none ends a wrong guess at once.

In the worst case the search is exponential, but real puzzles need few
guesses; each step costs $O(81)$ to find the next cell, and memory is the
grid and 27 masks.
