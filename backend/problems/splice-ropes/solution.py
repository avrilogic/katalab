import heapq

def splice_cost(ropes):
    heap = list(ropes)
    heapq.heapify(heap)
    cost = 0
    while len(heap) > 1:
        piece = heapq.heappop(heap) + heapq.heappop(heap)
        cost += piece
        heapq.heappush(heap, piece)
    return cost
