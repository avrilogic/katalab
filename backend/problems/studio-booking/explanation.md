The calendar is sorted, so it falls into three parts that you can walk
in one pass: blocks that end before the booking starts are copied as
they are; blocks that start no later than the booking ends overlap or
touch it, so widen the booking to cover each of them; everything after
that is copied again. Put the widened booking between the two copied
parts.

One pass: $O(n)$ time and the output. Appending the booking and merging
everything after a sort works too, but costs $O(n \log n)$.
