def shortest_shift(target, loads):
    best = 0
    for i in range(len(loads)):
        total = 0
        for j in range(i, len(loads)):
            total += loads[j]
            if total >= target:
                if best == 0 or j - i + 1 < best:
                    best = j - i + 1
                break
    return best
