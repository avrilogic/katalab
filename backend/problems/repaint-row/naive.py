def longest_repaint(fence, k):
    best = 0
    for start in range(len(fence)):
        count = [0] * 26
        top = 0
        for end in range(start, len(fence)):
            count[ord(fence[end]) - 65] += 1
            top = max(top, count[ord(fence[end]) - 65])
            if end - start + 1 - top <= k:
                best = max(best, end - start + 1)
    return best
