After one step any number below $10^{12}$ becomes at most 12 · 81 = 972, so
the game soon moves among small numbers. Either it reaches 1, or a number
repeats and the game loops. Remember the numbers seen in a set, or use
two walkers at different speeds (Floyd): if they meet anywhere but 1,
there is a loop.

Each step costs $O(\text{digits})$; the number of steps is small.
