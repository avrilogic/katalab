def tour_order(cases):
    out = []
    if not cases:
        return out
    top, bottom, left, right = 0, len(cases) - 1, 0, len(cases[0]) - 1
    while top <= bottom and left <= right:
        for c in range(left, right + 1):
            out.append(cases[top][c])
        top += 1
        for r in range(top, bottom + 1):
            out.append(cases[r][right])
        right -= 1
        if top <= bottom:
            for c in range(right, left - 1, -1):
                out.append(cases[bottom][c])
            bottom -= 1
        if left <= right:
            for r in range(bottom, top - 1, -1):
                out.append(cases[r][left])
            left += 1
    return out
