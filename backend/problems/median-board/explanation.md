Keep the guesses in two heaps: a max-heap with the lower half and a
min-heap with the upper half, the lower half holding one more when the
count is odd. A new guess goes into the lower half if it is not above
that half's top, otherwise into the upper half; then move one top across
if the sizes drift apart by more than that. The lower median is always
the top of the lower half.

Each guess costs $O(\log n)$: $O(n \log n)$ in all, memory $O(n)$. Sorting all
guesses again after each call costs $O(n^2 \log n)$, and even inserting
each guess into a sorted list moves $O(n)$ elements per call.
