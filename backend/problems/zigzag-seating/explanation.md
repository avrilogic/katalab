Three steps you know: find the middle with a slow and a fast pointer and
cut the list there; reverse the second half; then weave the halves
together, one node from the front half, one from the reversed back half,
until the back half is used up.

Each step walks the list once: $O(n)$ time, $O(1)$ extra memory. Putting the
nodes into an array and linking them from both ends is simpler and costs
$O(n)$ memory; in Rust that way, with a `VecDeque` of boxes, avoids a fight
with the borrow checker.
