Sort the strokes by start. Walk through them, keeping the end of the
current merged stretch: a stroke that starts after it begins a new
stretch; one that overlaps only extends it if it reaches further. Add up
the lengths of the merged stretches.

Sorting dominates: $O(n \log n)$.
