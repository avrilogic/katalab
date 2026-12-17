A small file browser lets people type a path and shows, after following
it, the shortest way to write where they ended up. The path starts at
the root `/`. Parts are separated by one or more `/`. The part `.` stays
in the same folder, `..` goes up one folder (at the root it stays
there), and every other part, `...` or `.notes` included, is the name of
a folder to go into.

Write `tidy_path`, which returns the tidy form: `/`, then the folder
names joined by single `/`, with no `/` at the end. The root alone is
`/`.
