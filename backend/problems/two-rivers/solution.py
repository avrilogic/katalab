def both_rivers(heights):
    rows, cols = len(heights), len(heights[0]) if heights else 0

    def reach(starts):
        seen = [[False] * cols for _ in range(rows)]
        stack = []
        for r, c in starts:
            if not seen[r][c]:
                seen[r][c] = True
                stack.append((r, c))
        while stack:
            y, x = stack.pop()
            for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= ny < rows and 0 <= nx < cols and not seen[ny][nx] and heights[ny][nx] >= heights[y][x]:
                    seen[ny][nx] = True
                    stack.append((ny, nx))
        return seen

    wend = reach([(0, c) for c in range(cols)] + [(r, 0) for r in range(rows)])
    ost = reach([(rows - 1, c) for c in range(cols)] + [(r, cols - 1) for r in range(rows)])
    return sum(wend[r][c] and ost[r][c] for r in range(rows) for c in range(cols))
