def best_bypass(gains):
    best, best_gain = 0, 0
    for i in range(len(gains)):
        gain = 1
        for j, g in enumerate(gains):
            if j != i:
                gain *= g
        if i == 0 or gain > best_gain:
            best, best_gain = i, gain
    return best
