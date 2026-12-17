def cheapest_plate(prices):
    lo, hi = 0, len(prices) - 1
    while lo < hi:
        mid = (lo + hi) // 2
        if prices[mid] > prices[hi]:
            lo = mid + 1
        else:
            hi = mid
    return prices[lo]
