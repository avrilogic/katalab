def typo_distance(typed, meant):
    row = list(range(len(meant) + 1))
    for i, a in enumerate(typed, 1):
        diagonal, row[0] = row[0], i
        for j, b in enumerate(meant, 1):
            above = row[j]
            row[j] = diagonal if a == b else 1 + min(diagonal, above, row[j - 1])
            diagonal = above
    return row[-1]
