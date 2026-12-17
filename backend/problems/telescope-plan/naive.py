def all_fit(starts, lengths):
    n = len(starts)
    for i in range(n):
        for j in range(i + 1, n):
            if starts[i] < starts[j] + lengths[j] and starts[j] < starts[i] + lengths[i]:
                return False
    return True
