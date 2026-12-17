def shared_prefix(words):
    if not words:
        return ""
    for i, c in enumerate(words[0]):
        if any(i >= len(w) or w[i] != c for w in words[1:]):
            return words[0][:i]
    return words[0]
