import heapq
from collections import Counter

def fewest_slots(jobs, gap):
    heap = [-c for c in Counter(jobs).values()]  # negated: the most jobs on top
    heapq.heapify(heap)
    slots = 0
    while heap:
        taken = [heapq.heappop(heap) for _ in range(min(gap + 1, len(heap)))]
        for c in taken:
            if c < -1:
                heapq.heappush(heap, c + 1)
        slots += gap + 1 if heap else len(taken)
    return slots
