Fill the row one position at a time. For the next position try every
letter that is still free: put it there, fill the rest of the row the
same way, then take it back and try the next one. Swapping the chosen
letter to the front of the free part does this without a list of used
letters. When the row is full, record it.

n letters have n! arrangements and each takes $O(n)$ to write down:
$O(n \cdot n!)$ time, and $O(n)$ memory besides the result. Nothing can be
faster, as the answer itself is that large.
