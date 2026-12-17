def all_in_runs(tiles, w):
    rest = list(tiles)
    while rest:
        start = min(rest)
        for v in range(start, start + w):
            if v not in rest:
                return False
            rest.remove(v)
    return True
