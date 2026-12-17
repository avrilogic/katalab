def smallest_load(crates, days):
    def days_needed(limit):
        count, load = 1, 0
        for w in crates:
            if load + w > limit:
                count += 1
                load = 0
            load += w
        return count

    lo, hi = max(crates), sum(crates)
    while lo < hi:
        mid = (lo + hi) // 2
        if days_needed(mid) <= days:
            hi = mid
        else:
            lo = mid + 1
    return lo
