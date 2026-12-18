Walk along the list with two pointers: `prev`, the part already turned,
and `cur`, the wagon to turn next. Remember `cur.next`, point `cur.next`
to `prev`, then move both one step on. When `cur` runs out, `prev` is the
new head.

Time $O(n)$, extra memory $O(1)$. In Rust the same steps move the boxes:
`take()` the next link, attach the turned part, and carry on.
