import heapq


def least_steepness(heights):
    rows, cols = len(heights), len(heights[0])
    done = [[False] * cols for _ in range(rows)]
    heap = [(0, 0, 0)]
    while heap:
        ramp, y, x = heapq.heappop(heap)
        if done[y][x]:
            continue
        done[y][x] = True
        if (y, x) == (rows - 1, cols - 1):
            return ramp
        for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= ny < rows and 0 <= nx < cols and not done[ny][nx]:
                step = abs(heights[ny][nx] - heights[y][x])
                heapq.heappush(heap, (max(ramp, step), ny, nx))
    return -1
