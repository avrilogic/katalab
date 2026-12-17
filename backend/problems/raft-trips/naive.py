def fewest_rafts(weights, limit):
    w = list(weights)
    rafts = 0
    while w:
        heavy = max(w)
        w.remove(heavy)
        rafts += 1
        if w and heavy + min(w) <= limit:
            w.remove(min(w))
    return rafts
