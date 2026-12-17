def narrowest_total(starts, widths, swimmers):
    total = 0
    for q in swimmers:
        best = -1
        for start, width in zip(starts, widths):
            if start <= q < start + width and (best == -1 or width < best):
                best = width
        total += best
    return total
