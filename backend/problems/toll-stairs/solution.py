def cheapest_climb(tolls):
    a, b = 0, 0  # cheapest way onto the step two below and one below
    for t in tolls:
        a, b = b, min(a, b) + t
    return min(a, b)
