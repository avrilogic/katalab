import heapq

def kth_loudest(levels, k):
    heap = []
    for v in levels:
        heapq.heappush(heap, v)
        if len(heap) > k:
            heapq.heappop(heap)
    return heap[0]
