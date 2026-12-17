from collections import deque

def window_peaks(waves, k):
    out, window = [], deque()
    for i, h in enumerate(waves):
        while window and waves[window[-1]] <= h:
            window.pop()
        window.append(i)
        if window[0] <= i - k:
            window.popleft()
        if i >= k - 1:
            out.append(waves[window[0]])
    return out
