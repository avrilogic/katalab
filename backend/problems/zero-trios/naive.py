def neutral_trios(charges):
    c = sorted(charges)
    n = len(c)
    found = set()
    for i in range(n):
        for j in range(i + 1, n):
            for k in range(j + 1, n):
                if c[i] + c[j] + c[k] == 0:
                    found.add((c[i], c[j], c[k]))
    return len(found)
