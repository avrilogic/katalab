def best_days(balance, k):
    total = sum(balance[:k])
    best = total
    for i in range(k, len(balance)):
        total += balance[i] - balance[i - k]
        best = max(best, total)
    return best
