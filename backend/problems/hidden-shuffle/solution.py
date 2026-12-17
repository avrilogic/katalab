def hides_shuffle(word, message):
    m = len(word)
    if m > len(message):
        return False
    need, have = [0] * 26, [0] * 26
    for c in word:
        need[ord(c) - 97] += 1
    for i, c in enumerate(message):
        have[ord(c) - 97] += 1
        if i >= m:
            have[ord(message[i - m]) - 97] -= 1
        if i >= m - 1 and have == need:
            return True
    return False
