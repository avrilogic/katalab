A hiking club spreads `n` walkers, numbered 0 to n - 1, over a mountain
range. Each pair `[a, b]` in `links` says that walkers `a` and `b` can
hear each other on the radio. A message is passed on from walker to
walker, so everyone who can be reached through a chain of links is in
the same circle.

Write `count_groups`, which returns the number of separate circles. A
walker without any link is a circle of their own.
