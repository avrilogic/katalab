import heapq

def merge_logs(logs):
    heap = [(log[0], r, 0) for r, log in enumerate(logs) if log]  # (time, log, position)
    heapq.heapify(heap)
    out = []
    while heap:
        time, r, at = heap[0]
        out.append(time)
        if at + 1 < len(logs[r]):
            heapq.heapreplace(heap, (logs[r][at + 1], r, at + 1))
        else:
            heapq.heappop(heap)
    return out
