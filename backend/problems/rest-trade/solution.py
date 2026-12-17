def best_with_rest(prices):
    if not prices:
        return 0
    hold, sold, free = -prices[0], 0, 0
    for p in prices[1:]:
        hold, sold, free = max(hold, free - p), hold + p, max(free, sold)
    return max(sold, free)
