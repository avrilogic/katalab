import heapq

def nearest_scooters(xs, ys, k):
    heap = []  # (-distance, -number): the worst pick is on top
    for i, (x, y) in enumerate(zip(xs, ys)):
        heapq.heappush(heap, (-(x * x + y * y), -i))
        if len(heap) > k:
            heapq.heappop(heap)
    return sorted(-i for _, i in heap)
