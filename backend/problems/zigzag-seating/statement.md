A cheese shop lines up its samples for a tasting as a linked list, from
the mildest to the strongest. The cheesemonger finds that boring and
serves them alternating from both ends: the first, then the last, then
the second, then the second last, and so on until they meet. Six
samples `a b c d e f` are served as `a f b e c d`.

Write `alternate_ends`, which rearranges the list in this order and
returns its head. Relink the nodes you have; do not build new ones.
