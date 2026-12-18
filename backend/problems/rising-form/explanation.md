Keep, for every length k, the smallest last value a rising chain of
length k can have so far: tails[k]. These tails are strictly increasing.
For each new value, find with a binary search the first tail that is not
smaller than it: the value replaces that tail (a chain of that length now
ends lower), or extends the longest chain if all tails are smaller. The
answer is the number of tails.

$O(n \log n)$ time, $O(n)$ memory. The direct table "longest chain ending at
race i" looks at every earlier race for each race: $O(n^2)$.
