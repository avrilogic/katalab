The bracket that must close next is always the one opened last: a stack.
Push every opening bracket. For a closing one, the top of the stack must
be its partner; pop it. At the end the stack must be empty.

Time $O(n)$, extra memory $O(n)$ in the worst case.
