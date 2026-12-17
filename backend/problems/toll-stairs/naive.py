def cheapest_climb(tolls):
    n, best = len(tolls), None
    stack = [(-1, 0)]  # every route: where it stands, what it paid
    while stack:
        at, paid = stack.pop()
        for step in (at + 1, at + 2):
            if step >= n:
                best = paid if best is None else min(best, paid)
            else:
                stack.append((step, paid + tolls[step]))
    return best
