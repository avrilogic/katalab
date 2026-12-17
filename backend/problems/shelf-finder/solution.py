def find_shelf(labels, wanted):
    lo, hi = 0, len(labels)
    while lo < hi:
        mid = (lo + hi) // 2
        if labels[mid] == wanted:
            return mid
        if labels[mid] < wanted:
            lo = mid + 1
        else:
            hi = mid
    return -1
