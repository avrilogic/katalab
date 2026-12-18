The largest square belongs to one of the two ends: the most negative or
the most positive offset. Put one pointer at each end, compare the two
squares, write the larger one into the last free place of the answer
and move that pointer inwards. Fill the answer from the back to the
front.

Time $O(n)$, memory only the answer. Squaring everything and sorting it
again is $O(n \log n)$.
