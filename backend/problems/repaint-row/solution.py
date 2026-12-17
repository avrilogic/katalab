def longest_repaint(fence, k):
    count = [0] * 26
    start = top = 0
    for end, c in enumerate(fence):
        count[ord(c) - 65] += 1
        top = max(top, count[ord(c) - 65])
        if end - start + 1 - top > k:
            count[ord(fence[start]) - 65] -= 1
            start += 1
    return len(fence) - start
