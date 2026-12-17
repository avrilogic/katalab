def sorted_pair(prices, budget):
    i, j = 0, len(prices) - 1
    while i < j:
        total = prices[i] + prices[j]
        if total == budget:
            return [i, j]
        if total < budget:
            i += 1
        else:
            j -= 1
    return []
