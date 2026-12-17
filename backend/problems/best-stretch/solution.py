def best_stretch(changes):
    best = cur = changes[0]
    for v in changes[1:]:
        cur = max(v, cur + v)
        best = max(best, cur)
    return best
