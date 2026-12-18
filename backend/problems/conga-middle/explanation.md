Send two pointers down the line together: `slow` one dancer per step,
`fast` two. When `fast` runs out of dancers, `slow` has covered half the
way and stands on the middle; with an even number it is the second of the
two middle dancers.

One walk: time $O(n)$, extra memory $O(1)$. Counting first and walking to
n / 2 afterwards is also $O(n)$, in two walks; in Rust that is the simpler
way, as it only needs shared references and then moves along the boxes.
