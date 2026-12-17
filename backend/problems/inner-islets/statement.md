A drone photographs a stretch of coast and turns the picture into a grid:
1 is rock, 0 is water. Rock squares that share a side form one islet. An
islet that touches the edge of the picture may go on beyond it, so the
bird counters only trust the islets that lie completely inside the
picture.

Write `inner_islets`, which counts the islets with no square on the edge
of the grid. All rows have the same length.
