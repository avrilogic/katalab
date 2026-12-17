def shortest_shift(target, loads):
    best, total, start = 0, 0, 0
    for end, n in enumerate(loads):
        total += n
        while total >= target:
            length = end - start + 1
            best = length if best == 0 else min(best, length)
            total -= loads[start]
            start += 1
    return best
