A town archive keeps its boxes on shelves, all shelves equally long. On
each shelf the box numbers increase from left to right, and every shelf
begins with a number larger than the last box of the shelf above it. A
clerk asks whether box `wanted` is there; the archivist wants to look at
as few labels as possible.

Write `has_box`, which returns whether `wanted` stands in `shelves`. It
should need about $\log_2(\text{rows} \times \text{cols})$ looks.
