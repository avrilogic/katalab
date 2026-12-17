import heapq


def letter_order(words):
    letters = sorted(set("".join(words)))
    after = {c: set() for c in letters}
    before = dict.fromkeys(letters, 0)
    for a, b in zip(words, words[1:]):
        for x, y in zip(a, b):
            if x != y:
                if y not in after[x]:
                    after[x].add(y)
                    before[y] += 1
                break
        else:
            if len(a) > len(b):
                return ""
    ready = [c for c in letters if before[c] == 0]
    heapq.heapify(ready)
    out = []
    while ready:
        c = heapq.heappop(ready)
        out.append(c)
        for d in after[c]:
            before[d] -= 1
            if before[d] == 0:
                heapq.heappush(ready, d)
    return "".join(out) if len(out) == len(letters) else ""
