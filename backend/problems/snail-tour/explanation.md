Keep four borders: the top and bottom rows and the left and right
columns not yet visited. Walk the top row and move the top border down,
walk the right column and move the right border in, then the bottom row
and the left column the same way, as long as the borders have not
crossed. The checks before the bottom row and the left column matter
for a single remaining row or column, which must not be read twice.

Every case is read once: $O(\text{rows} \times \text{cols})$ time, no memory beyond the
answer.
