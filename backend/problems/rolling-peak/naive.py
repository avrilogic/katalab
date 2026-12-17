def window_peaks(waves, k):
    out = []
    for i in range(len(waves) - k + 1):
        top = waves[i]
        for j in range(i + 1, i + k):
            if waves[j] > top:
                top = waves[j]
        out.append(top)
    return out
