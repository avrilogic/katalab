def longest_fresh(log):
    best, start, last = 0, 0, {}
    for i, c in enumerate(log):
        if last.get(c, -1) >= start:
            start = last[c] + 1
        last[c] = i
        best = max(best, i - start + 1)
    return best
