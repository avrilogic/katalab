def best_circle(visitors):
    n = len(visitors)
    if n == 1:
        return visitors[0]
    best = 0
    for cut in range(n):  # leave bench cut out and solve the row after it
        take, skip = 0, 0
        for k in range(1, n):
            v = visitors[(cut + k) % n]
            take, skip = skip + v, max(take, skip)
        best = max(best, take, skip)
    return best
