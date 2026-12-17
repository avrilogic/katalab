A model railway keeps its train as a chain of wagons: each wagon knows
only the wagon behind it. At the end of the line the train has to go
back, so the chain must be turned around: the last wagon becomes the
first, and every wagon now points to the one that used to be in front
of it.

Write `reverse_train`, which reverses the list and returns its new head.
Reuse the wagons you get; do not build new ones.
