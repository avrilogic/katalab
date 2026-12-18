Cut the range in the middle. At least one half is sorted, which you can
see by comparing its ends. If the wanted number lies within the sorted
half's range, search there; otherwise in the other half.

Each step halves the range: $O(\log n)$ time, $O(1)$ memory.
