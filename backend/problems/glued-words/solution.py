def can_split(tape, words):
    known = set(words)
    longest = max(map(len, words), default=0)
    ok = [True] + [False] * len(tape)  # ok[i]: the first i letters can be cut
    for end in range(1, len(tape) + 1):
        for start in range(max(0, end - longest), end):
            if ok[start] and tape[start:end] in known:
                ok[end] = True
                break
    return ok[-1]
