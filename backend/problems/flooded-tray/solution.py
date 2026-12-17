def after_flood(tray):
    if not tray:
        return tray
    rows, cols = len(tray), len(tray[0])
    first_row = 0 in tray[0]
    first_col = any(row[0] == 0 for row in tray)
    for r in range(1, rows):
        for c in range(1, cols):
            if tray[r][c] == 0:
                tray[r][0] = tray[0][c] = 0
    for r in range(1, rows):
        for c in range(1, cols):
            if tray[r][0] == 0 or tray[0][c] == 0:
                tray[r][c] = 0
    if first_row:
        tray[0] = [0] * cols
    if first_col:
        for row in tray:
            row[0] = 0
    return tray
