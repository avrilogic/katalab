def best_bypass(gains):
    n = len(gains)
    left = [1] * n
    for i in range(1, n):
        left[i] = left[i - 1] * gains[i - 1]
    best, best_gain, right = 0, 0, 1
    for i in range(n - 1, -1, -1):
        gain = left[i] * right
        if i == n - 1 or gain >= best_gain:
            best, best_gain = i, gain
        right *= gains[i]
    return best
