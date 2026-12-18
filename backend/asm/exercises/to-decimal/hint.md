Before each `div`, `rdx` must be 0. `out` comes in `rsi`, which `div` does
not touch, but keep the count of digits somewhere safe, such as `r9`, to
know how many to pop.
