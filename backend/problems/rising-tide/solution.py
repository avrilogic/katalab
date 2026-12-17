import heapq


def earliest_crossing(flat):
    rows, cols = len(flat), len(flat[0])
    done = [[False] * cols for _ in range(rows)]
    heap = [(flat[0][0], 0, 0)]
    while heap:
        t, y, x = heapq.heappop(heap)
        if done[y][x]:
            continue
        done[y][x] = True
        if (y, x) == (rows - 1, cols - 1):
            return t
        for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= ny < rows and 0 <= nx < cols and not done[ny][nx]:
                heapq.heappush(heap, (max(t, flat[ny][nx]), ny, nx))
    return -1
