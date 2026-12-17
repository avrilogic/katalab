def can_reach(presets, goal):
    got = [False, False, False]  # some kept preset hits the goal in this level
    for p in presets:
        if all(p[k] <= goal[k] for k in range(3)):
            for k in range(3):
                if p[k] == goal[k]:
                    got[k] = True
    return all(got)
