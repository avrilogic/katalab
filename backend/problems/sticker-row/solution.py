def fewest_stickers(points):
    n = len(points)
    give = [1] * n
    for i in range(1, n):
        if points[i] > points[i - 1]:
            give[i] = give[i - 1] + 1
    for i in range(n - 2, -1, -1):
        if points[i] > points[i + 1]:
            give[i] = max(give[i], give[i + 1] + 1)
    return sum(give)
