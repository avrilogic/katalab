def kth_loudest(levels, k):
    rest = list(levels)
    for _ in range(k - 1):
        rest.remove(max(rest))
    return max(rest)
