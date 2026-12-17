def shortest_cut(banner, word):
    need = [0] * 26
    for c in word:
        need[ord(c) - 97] += 1
    missing = len(word)
    best_start, best_len = 0, len(banner) + 1
    start = 0
    for end, c in enumerate(banner):
        i = ord(c) - 97
        if need[i] > 0:
            missing -= 1
        need[i] -= 1
        while missing == 0:
            if end - start + 1 < best_len:
                best_start, best_len = start, end - start + 1
            j = ord(banner[start]) - 97
            need[j] += 1
            if need[j] > 0:
                missing += 1
            start += 1
    if best_len > len(banner):
        return ""
    return banner[best_start:best_start + best_len]
