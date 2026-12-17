def best_route(donations):
    skip = take = 0
    for d in donations:
        skip, take = max(skip, take), skip + d
    return max(skip, take)
