def median_total(guesses):
    total = 0
    for m in range(1, len(guesses) + 1):
        total += sorted(guesses[:m])[(m - 1) // 2]
    return total
