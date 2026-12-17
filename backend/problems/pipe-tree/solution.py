def is_tree(n, pipes):
    if len(pipes) != n - 1:
        return False
    leader = list(range(n))

    def find(x):
        while leader[x] != x:
            leader[x] = leader[leader[x]]
            x = leader[x]
        return x

    for a, b in pipes:
        a, b = find(a), find(b)
        if a == b:
            return False
        leader[a] = b
    return True
