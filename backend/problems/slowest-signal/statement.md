A fire alarm network has `n` control boxes, numbered 0 to n - 1. Each
wire `[from, to, ms]` carries a signal in one direction, taking `ms`
milliseconds. When box `start` goes off, every box passes the alarm on
along all its wires as soon as it hears it.

Write `slowest_signal`, which returns after how many milliseconds the
last box hears the alarm, or -1 if some box never does.
