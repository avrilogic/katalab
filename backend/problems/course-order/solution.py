def can_plan(n, needs):
    open_ = [0] * n
    after = [[] for _ in range(n)]
    for a, b in needs:
        after[b].append(a)
        open_[a] += 1
    ready = [i for i in range(n) if open_[i] == 0]
    taken = 0
    while ready:
        w = ready.pop()
        taken += 1
        for nxt in after[w]:
            open_[nxt] -= 1
            if open_[nxt] == 0:
                ready.append(nxt)
    return taken == n
