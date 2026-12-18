Instead of trying every reading, keep the range of how many brackets can
be open after each sign: low and high. `(` raises both, `)` lowers
both, `*` lowers low and raises high. If high drops below 0, even the
most generous reading has a `)` too many: no. low never needs to go
below 0, as a reading that would do so is not allowed; clamp it. Every
count between low and high is reachable, so at the end the line can be
balanced exactly when low is 0.

$O(n)$ time, $O(1)$ memory. Trying all readings costs $O(3^k)$ for k smudges.
