Write the string from left to right and keep two counts: brackets opened
and brackets closed. An opening bracket may come while fewer than n are
open; a closing bracket only while fewer are closed than opened. Try
both, go deeper, take the bracket back. Every path that reaches 2n
characters is a nested string, and no path ever runs into a dead end.

Generating all $2^{2n}$ strings and keeping the nested ones works too, but
wastes most of its time. The search only makes the answers: about
$\frac{4^n}{n^{1.5}}$ of them, each 2n long, with $O(n)$ memory besides the result.
