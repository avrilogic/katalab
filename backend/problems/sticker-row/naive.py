def fewest_stickers(points):
    n = len(points)
    give = [1] * n
    i = 0
    while i < n:  # fix the first broken rule, then check again from the start
        if i > 0 and points[i] > points[i - 1] and give[i] <= give[i - 1]:
            give[i] = give[i - 1] + 1
            i = 0
        elif i + 1 < n and points[i] > points[i + 1] and give[i] <= give[i + 1]:
            give[i] = give[i + 1] + 1
            i = 0
        else:
            i += 1
    return sum(give)
