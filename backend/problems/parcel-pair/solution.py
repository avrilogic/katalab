def parcel_pair(weights, limit):
    first = {}
    for j, w in enumerate(weights):
        if limit - w in first:
            return [first[limit - w], j]
        first.setdefault(w, j)
    return []
