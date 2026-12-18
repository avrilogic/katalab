Keep `tail`, the last node of the part already done (at first a dummy
node in front of the head). From there, check that k more nodes exist;
if not, the rest stays as it is. Otherwise reverse those k nodes as in
"Reverse the Train", hang the reversed group behind `tail`, and connect
its new end, the group's old first node, to what follows. That node is
the `tail` for the next group.

Every node is counted once and turned once: $O(n)$ time, $O(1)$ extra
memory. In Rust, take the group off the front with `take()`, reverse it,
and walk a `&mut` link k steps to the new end.
