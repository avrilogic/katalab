Add up the first k days. Then slide the window one day at a time: add the
day that comes in and subtract the one that drops out, and keep the
largest total. Start the best with the first window, not with 0: all
totals may be negative.

Time $O(n)$, extra memory $O(1)$. Adding up every window afresh costs
$O(n \cdot k)$.
