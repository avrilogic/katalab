def grid_paths(floor):
    if not floor or not floor[0]:
        return 0
    cols = len(floor[0])
    row = [0] * cols
    row[0] = 1
    for line in floor:
        for c in range(cols):
            if line[c] == 1:
                row[c] = 0
            elif c > 0:
                row[c] += row[c - 1]
    return row[-1]
