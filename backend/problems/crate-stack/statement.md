A warehouse robot builds a single stack of crates: it can put a crate
on top or take the top one off. The forklift driver keeps asking for
the weight of the lightest crate in the stack right now, and wants the
answer at once, however high the stack is.

The robot's log is a list of operations: `"push"` puts a crate of
`weights[i]` kilograms on top, `"pop"` takes the top crate off, `"min"`
asks for the lightest weight in the stack. `weights[i]` is 0 where the
operation is not `"push"`. The log never pops or asks on an empty
stack; a weight below 0 is a crate of helium balloons.

Write `stack_log`, which returns the answers to all `"min"` operations,
in order. Every operation should take $O(1)$ time.
