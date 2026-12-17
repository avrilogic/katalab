def smallest_load(crates, days):
    limit = max(crates)
    while True:
        count, load = 1, 0
        for w in crates:
            if load + w > limit:
                count += 1
                load = 0
            load += w
        if count <= days:
            return limit
        limit += 1
