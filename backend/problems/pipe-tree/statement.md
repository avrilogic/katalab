A greenhouse waters its beds from `n` tanks, numbered 0 to n - 1. Each
pair `[a, b]` in `pipes` is a pipe between tanks `a` and `b`. The
gardener wants a layout without waste: every tank must be reachable from
every other through the pipes, and there must be no loop, so that between
any two tanks the water has exactly one way.

Write `is_tree`, which tells whether the pipes form such a layout.
