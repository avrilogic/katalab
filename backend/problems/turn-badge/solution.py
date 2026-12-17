def turn_right(picture):
    n = len(picture)
    for r in range(n):
        for c in range(r + 1, n):
            picture[r][c], picture[c][r] = picture[c][r], picture[r][c]
    for row in picture:
        row.reverse()
    return picture
