from collections import defaultdict

def count_stretches(changes, gain):
    seen = defaultdict(int)
    seen[0] = 1
    running = total = 0
    for c in changes:
        running += c
        total += seen.get(running - gain, 0)
        seen[running] += 1
    return total
