Put one pointer at the start and one at the end. Move each inwards past
characters that do not count, then compare the two characters without
regard to case. If they differ, the text is no mirror; if the pointers
meet, it is.

Time $O(n)$, extra memory $O(1)$: no cleaned copy of the text is needed.
