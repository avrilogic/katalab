def even_loads(crates):
    total = sum(crates)
    if total % 2:
        return False
    half = total // 2
    reach = [True] + [False] * half  # reach[s]: some crates weigh s together
    for w in crates:
        for s in range(half, w - 1, -1):
            if reach[s - w]:
                reach[s] = True
    return reach[half]
