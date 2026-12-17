def longest_run(serials):
    best = 0
    for x in serials:
        length = 1
        while x + length in serials:
            length += 1
        best = max(best, length)
    return best
