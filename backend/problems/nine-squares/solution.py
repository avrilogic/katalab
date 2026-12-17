def fill_grid(grid):
    g = [row[:] for row in grid]
    rows, cols, boxes = [0] * 9, [0] * 9, [0] * 9
    empty = []
    for r in range(9):
        for c in range(9):
            if g[r][c]:
                bit = 1 << g[r][c]
                rows[r] |= bit
                cols[c] |= bit
                boxes[r // 3 * 3 + c // 3] |= bit
            else:
                empty.append((r, c))

    def solve():
        best, best_free, best_count = None, 0, 10
        for r, c in empty:
            if g[r][c] == 0:
                free = ~(rows[r] | cols[c] | boxes[r // 3 * 3 + c // 3]) & 0x3FE
                count = bin(free).count("1")
                if count < best_count:
                    best, best_free, best_count = (r, c), free, count
        if best is None:
            return True
        r, c = best
        b = r // 3 * 3 + c // 3
        for d in range(1, 10):
            bit = 1 << d
            if best_free & bit:
                g[r][c] = d
                rows[r] |= bit
                cols[c] |= bit
                boxes[b] |= bit
                if solve():
                    return True
                rows[r] &= ~bit
                cols[c] &= ~bit
                boxes[b] &= ~bit
                g[r][c] = 0
        return False

    solve()
    return g
