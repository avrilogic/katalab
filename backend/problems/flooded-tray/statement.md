A greenhouse grows seedlings in trays of cells, and its sensor grid
reports each seedling's height in millimetres. A height of 0 means the
drip line under that cell burst: the water floods the cell's whole row
and its whole column, and every seedling there is lost, so its height
becomes 0 as well. Only the cells that read 0 before the flooding
burst; a seedling lost to the water floods nothing more.

Write `after_flood`, which returns the heights after the flooding.
