def longest_run(serials):
    have = set(serials)
    best = 0
    for x in have:
        if x - 1 in have:
            continue
        length = 1
        while x + length in have:
            length += 1
        best = max(best, length)
    return best
