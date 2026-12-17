Keep one set of seen digits for every row, every column and every box;
the box of square `(r, c)` is `(r / 3) * 3 + c / 3`. Visit each filled
square once: if its digit is already in one of its three sets, a rule is
broken; otherwise add it to all three.

With nine digits a set fits into the bits of one number. The grid is
fixed, so the work is constant: 81 squares, 27 small sets. Checking
each square against its whole row, column and box also works, at about
20 times the comparisons.
