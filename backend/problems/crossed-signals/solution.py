def is_mix(first, second, heard):
    n, m = len(first), len(second)
    if n + m != len(heard):
        return False
    ok = [False] * (m + 1)  # row i of the table: ok[j] for i letters of first
    for i in range(n + 1):
        for j in range(m + 1):
            if i == 0 and j == 0:
                ok[j] = True
            else:
                c = heard[i + j - 1]
                ok[j] = (i > 0 and ok[j] and first[i - 1] == c) or (j > 0 and ok[j - 1] and second[j - 1] == c)
    return ok[m]
