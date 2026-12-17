def nearest_scooters(xs, ys, k):
    dist = [x * x + y * y for x, y in zip(xs, ys)]
    out = []
    for i, di in enumerate(dist):
        closer = sum(1 for j, dj in enumerate(dist) if dj < di or (dj == di and j < i))
        if closer < k:
            out.append(i)
    return out
