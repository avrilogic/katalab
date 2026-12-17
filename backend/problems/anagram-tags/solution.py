def is_rearrangement(written, printed):
    if len(written) != len(printed):
        return False
    count = [0] * 26
    for a, b in zip(written, printed):
        count[ord(a) - 97] += 1
        count[ord(b) - 97] -= 1
    return all(c == 0 for c in count)
