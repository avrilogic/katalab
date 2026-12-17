def count_groups(n, links):
    leader = list(range(n))
    size = [1] * n

    def find(x):
        while leader[x] != x:
            leader[x] = leader[leader[x]]
            x = leader[x]
        return x

    groups = n
    for a, b in links:
        a, b = find(a), find(b)
        if a == b:
            continue
        if size[a] < size[b]:
            a, b = b, a
        leader[b] = a
        size[a] += size[b]
        groups -= 1
    return groups
