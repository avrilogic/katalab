Decide coin by coin: take it or leave it. That is a tree of $2^n$ choices,
which a recursion walks: at depth i, try both branches with the amount
that is left. Prune a branch as soon as the amount left is negative; with
the coins sorted from large to small this cuts the tree early.

Worst case $O(2^n)$ calls, fine for 15 coins. For many coins and small
amounts, counting with a table (dynamic programming) is faster.
