After the first i moves, keep for every position how many choices lead
there. The next move of length m sends every count to the position + m
and to the position − m. Positions stay between −S and S, where S is the
sum of all lengths, so an array of 2S + 1 counts with an offset of S is
enough. The answer is the count at the target, 0 if it lies outside.

$O(n \cdot S)$ time, $O(S)$ memory. Trying every choice of directions costs
$O(2^n)$: about $10^{12}$ for 40 moves.
