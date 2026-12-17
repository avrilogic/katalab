def widest_xor(seeds):
    best = 0
    for i, a in enumerate(seeds):
        for b in seeds[i + 1:]:
            best = max(best, a ^ b)
    return best
