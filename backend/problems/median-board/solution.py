import heapq

def median_total(guesses):
    low, high = [], []  # low holds the lower half negated, high the upper half
    total = 0
    for g in guesses:
        if not low or g <= -low[0]:
            heapq.heappush(low, -g)
        else:
            heapq.heappush(high, g)
        if len(low) > len(high) + 1:
            heapq.heappush(high, -heapq.heappop(low))
        elif len(high) > len(low):
            heapq.heappush(low, -heapq.heappop(high))
        total -= low[0]
    return total
