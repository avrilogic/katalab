def slowest_pace(piles, hours):
    lo, hi = 1, max(piles)
    while lo < hi:
        k = (lo + hi) // 2
        if sum((p + k - 1) // k for p in piles) <= hours:
            hi = k
        else:
            lo = k + 1
    return lo
