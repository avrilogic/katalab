def longest_rise(points):
    best = [1] * len(points)  # longest chain ending at race i
    for i in range(len(points)):
        for j in range(i):
            if points[j] < points[i] and best[j] + 1 > best[i]:
                best[i] = best[j] + 1
    return max(best, default=0)
