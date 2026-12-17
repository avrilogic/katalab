def longest_trail(heights):
    rows, cols = len(heights), len(heights[0]) if heights else 0
    order = sorted(((heights[r][c], r, c) for r in range(rows) for c in range(cols)), reverse=True)
    up = [[1] * cols for _ in range(rows)]  # longest trail starting at a square
    for h, r, c in order:
        for y, x in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
            if 0 <= y < rows and 0 <= x < cols and heights[y][x] > h:
                up[r][c] = max(up[r][c], up[y][x] + 1)
    return max((u for row in up for u in row), default=0)
