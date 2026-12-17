import heapq

def narrowest_total(starts, widths, swimmers):
    zones = sorted(zip(starts, widths))
    heap, i, total = [], 0, 0
    for q in sorted(swimmers):
        while i < len(zones) and zones[i][0] <= q:
            start, width = zones[i]
            heapq.heappush(heap, (width, start + width - 1))
            i += 1
        while heap and heap[0][1] < q:
            heapq.heappop(heap)
        total += heap[0][0] if heap else -1
    return total
