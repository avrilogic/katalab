A town with a perfect grid of streets sets up charging posts for
e-scooters, each at a point `[x, y]`. The posts must share one power
network: every post connected to every other, directly or through other
posts. Cables run under the streets, so a cable between two posts is
|x1 - x2| + |y1 - y2| long, and cables only join at posts.

Write `cable_length`, which returns the least total length of cable that
connects all posts.
