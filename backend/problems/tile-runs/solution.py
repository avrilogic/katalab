from collections import Counter


def all_in_runs(tiles, w):
    if len(tiles) % w:
        return False
    left = Counter(tiles)
    for v in sorted(left):
        k = left[v]
        if k == 0:
            continue
        for u in range(v, v + w):  # k runs start at v
            if left[u] < k:
                return False
            left[u] -= k
    return True
