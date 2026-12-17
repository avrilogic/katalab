def cable_length(posts):
    n = len(posts)
    if n == 0:
        return 0
    inside = [False] * n
    dist = [None] * n
    dist[0] = 0
    total = 0
    for _ in range(n):
        u = min((i for i in range(n) if not inside[i] and dist[i] is not None), key=lambda i: dist[i])
        inside[u] = True
        total += dist[u]
        ux, uy = posts[u]
        for v in range(n):
            if not inside[v]:
                d = abs(posts[v][0] - ux) + abs(posts[v][1] - uy)
                if dist[v] is None or d < dist[v]:
                    dist[v] = d
    return total
