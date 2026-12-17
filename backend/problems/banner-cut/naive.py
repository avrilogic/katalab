def shortest_cut(banner, word):
    need = [0] * 26
    for c in word:
        need[ord(c) - 97] += 1
    best = None
    for start in range(len(banner)):
        have = [0] * 26
        for end in range(start, len(banner)):
            have[ord(banner[end]) - 97] += 1
            if all(have[i] >= need[i] for i in range(26)):
                if best is None or end - start + 1 < len(best):
                    best = banner[start:end + 1]
                break
    return best or ""
