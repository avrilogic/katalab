def _row(vals):
    take, skip = 0, 0
    for v in vals:
        take, skip = skip + v, max(take, skip)
    return max(take, skip)


def best_circle(visitors):
    if len(visitors) == 1:
        return visitors[0]
    return max(_row(visitors[1:]), _row(visitors[:-1]))
