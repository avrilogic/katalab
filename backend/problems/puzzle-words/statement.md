The puzzle page of a weekend paper prints a grid of letters and a list
of words. A word counts as hidden if you can trace it letter by letter,
each step going to a square that touches the last one at a side (up,
down, left or right, not diagonally), and no square used twice for the
same word. Before printing, the editor checks which words of the list
really are in the grid.

Write `found_words`, which returns the positions in `words` (counting
from 0) of every hidden word, in ascending order. A word that is listed
twice is reported at both positions. All rows have the same length.
