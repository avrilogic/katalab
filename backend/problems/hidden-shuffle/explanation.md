Two strings are shuffles of each other when they count the same letters.
Count the letters of `word`, then slide a window of the same length over
`message`: when it moves one step, add the letter that comes in and
remove the one that drops out. Compare the 26 counts at every step (or
keep track of how many of them already agree).

Time $O(26 \cdot n)$, extra memory $O(1)$. Sorting every stretch and comparing it
with the sorted word costs $O(n \cdot m \log m)$ for a word of length m.
