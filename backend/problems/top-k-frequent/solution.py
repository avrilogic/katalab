from collections import Counter

def most_requested(requests, k):
    count = Counter(requests)
    buckets = [[] for _ in range(len(requests) + 1)]
    for song, c in count.items():
        buckets[c].append(song)
    out = []
    for c in range(len(requests), 0, -1):
        out.extend(buckets[c])
        if len(out) >= k:
            break
    return out[:k]
