Keep a second stack beside the crates: for every crate, the lightest
weight of the stack up to and including it. Pushing `w` puts
`min(w, lightest below)` on the second stack; popping removes the top of
both; the answer to `"min"` is the top of the second stack.

Every operation is $O(1)$, the memory $O(n)$. Searching the whole stack for
its lightest crate at every `"min"` is $O(n)$ per question, $O(n^2)$ for a
long log.
