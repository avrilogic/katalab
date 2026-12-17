def found_words(grid, words):
    trie = [{}]  # node -> {letter: child}; 0 is the root
    ends = []
    for w in words:
        n = 0
        for ch in w:
            if ch not in trie[n]:
                trie[n][ch] = len(trie)
                trie.append({})
            n = trie[n][ch]
        ends.append(n)
    reached = [False] * len(trie)  # the prefix of this node occurs in the grid
    cells = [list(row) for row in grid]
    rows, cols = len(cells), len(cells[0]) if cells else 0

    def walk(r, c, node):
        if not (0 <= r < rows and 0 <= c < cols):
            return
        letter = cells[r][c]
        child = trie[node].get(letter)
        if child is None:
            return
        reached[child] = True
        cells[r][c] = "#"  # on the current path
        for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
            walk(nr, nc, child)
        cells[r][c] = letter

    for r in range(rows):
        for c in range(cols):
            walk(r, c, 0)
    return [i for i, e in enumerate(ends) if e and reached[e]]
