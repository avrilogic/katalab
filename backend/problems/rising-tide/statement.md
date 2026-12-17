A tidal flat is mapped as a grid of ground heights in centimetres. The
tide comes in evenly: at minute `t` the water stands `t` centimetres high
everywhere. A flat-bottomed boat waits on the top left square. It may
only be on a square whose ground is under water, that is, no higher than
the water, and it moves between squares that share a side as fast as it
likes.

Write `earliest_crossing`, which returns the first minute at which the
boat can be on the bottom right square, having come from the top left.
All rows have the same length.
