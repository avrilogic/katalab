Start a search from every square that has the first letter. From there
step to a neighbour with the next letter, mark the square as used, go on,
and unmark it when you come back. Stop as soon as the whole word is found.

Worst case $O(\text{cells} \cdot 4^{\text{length}})$, small for these sizes, and pruning by the
letters cuts most branches at once.
