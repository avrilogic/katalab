def kth_fastest(first, second, k):
    lo, hi = max(0, k - len(second)), min(k, len(first))
    while lo < hi:
        i = (lo + hi) // 2
        if first[i] < second[k - i - 1]:
            lo = i + 1
        else:
            hi = i
    i, j = lo, k - lo
    if i == 0:
        return second[j - 1]
    if j == 0:
        return first[i - 1]
    return max(first[i - 1], second[j - 1])
