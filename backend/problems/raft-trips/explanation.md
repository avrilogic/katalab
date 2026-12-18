Sort the weights and put one pointer on the lightest and one on the
heaviest person left. The heaviest has to cross anyway; if the lightest
fits beside them, they share the raft, otherwise nobody fits and the
heaviest goes alone. Either way one raft is used and the heavy pointer
moves.

Pairing the heaviest with the lightest is never worse: whoever else
could join them is at least as heavy. Sorting is $O(n \log n)$, the walk
$O(n)$. Searching the lightest and heaviest left anew for every raft is
$O(n^2)$.
