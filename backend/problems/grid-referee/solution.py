def fits_rules(grid):
    seen = set()
    for r, row in enumerate(grid):
        for c, d in enumerate(row):
            if d == 0:
                continue
            keys = (("row", r, d), ("col", c, d), ("box", r // 3 * 3 + c // 3, d))
            if any(k in seen for k in keys):
                return False
            seen.update(keys)
    return True
