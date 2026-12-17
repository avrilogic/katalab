def best_stretch(changes):
    best = changes[0]
    for i in range(len(changes)):
        total = 0
        for j in range(i, len(changes)):
            total += changes[j]
            best = max(best, total)
    return best
