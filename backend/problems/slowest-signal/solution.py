import heapq

def slowest_signal(n, wires, start):
    out = [[] for _ in range(n)]
    for a, b, ms in wires:
        out[a].append((b, ms))
    heard = [None] * n
    queue = [(0, start)]
    while queue:
        t, box = heapq.heappop(queue)
        if heard[box] is not None:
            continue
        heard[box] = t
        for nxt, ms in out[box]:
            if heard[nxt] is None:
                heapq.heappush(queue, (t + ms, nxt))
    return -1 if None in heard else max(heard)
