def count_endings(moves, target):
    ways = {0: 1}  # position -> number of choices that end there
    for m in moves:
        after = {}
        for pos, w in ways.items():
            after[pos + m] = after.get(pos + m, 0) + w
            after[pos - m] = after.get(pos - m, 0) + w
        ways = after
    return ways.get(target, 0)
