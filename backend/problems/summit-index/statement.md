A hiking app records the height at every waypoint of a tour over a
single mountain: from the start the path only climbs, after the summit
it only descends, and no two neighbouring waypoints are equally high. A
tour may also end on the summit or start there. Reading a waypoint from
the slow memory card costs time, so the app should read few of them.

Write `summit_index`, which returns the position of the summit, the
highest waypoint, counting from 0. It should need about $\log_2(n)$ looks.
