def has_box(shelves, wanted):
    if not shelves or not shelves[0]:
        return False
    cols = len(shelves[0])
    lo, hi = 0, len(shelves) * cols - 1
    while lo <= hi:
        mid = (lo + hi) // 2
        v = shelves[mid // cols][mid % cols]
        if v == wanted:
            return True
        if v < wanted:
            lo = mid + 1
        else:
            hi = mid - 1
    return False
