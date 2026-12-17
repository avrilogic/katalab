def best_profit(prices):
    best, low = 0, float("inf")
    for p in prices:
        best = max(best, p - low)
        low = min(low, p)
    return int(best)
