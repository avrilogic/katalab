def inner_islets(photo):
    rows, cols = len(photo), len(photo[0]) if photo else 0
    seen = [[False] * cols for _ in range(rows)]

    def fill(r, c):
        seen[r][c] = True
        stack = [(r, c)]
        while stack:
            y, x = stack.pop()
            for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= ny < rows and 0 <= nx < cols and photo[ny][nx] == 1 and not seen[ny][nx]:
                    seen[ny][nx] = True
                    stack.append((ny, nx))

    for r in range(rows):
        for c in range(cols):
            on_edge = r in (0, rows - 1) or c in (0, cols - 1)
            if on_edge and photo[r][c] == 1 and not seen[r][c]:
                fill(r, c)
    count = 0
    for r in range(rows):
        for c in range(cols):
            if photo[r][c] == 1 and not seen[r][c]:
                count += 1
                fill(r, c)
    return count
