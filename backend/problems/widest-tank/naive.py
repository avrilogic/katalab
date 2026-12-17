def widest_tank(walls):
    best = 0
    for i in range(len(walls)):
        for j in range(i + 1, len(walls)):
            best = max(best, (j - i) * min(walls[i], walls[j]))
    return best
