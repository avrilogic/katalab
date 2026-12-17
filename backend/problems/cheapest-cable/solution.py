def cheapest_network(n, cables):
    parent = list(range(n))
    def root(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    total = links = 0
    for a, b, cost in sorted(cables, key=lambda c: c[2]):
        ra, rb = root(a), root(b)
        if ra != rb:
            parent[ra] = rb
            total += cost
            links += 1
    return total if links == n - 1 else -1
