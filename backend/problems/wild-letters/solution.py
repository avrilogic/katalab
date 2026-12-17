END = "$"  # marks a node where a word ends

def fits(node, p, i):
    if i == len(p):
        return END in node
    if p[i] != ".":
        child = node.get(p[i])
        return child is not None and fits(child, p, i + 1)
    return any(fits(child, p, i + 1) for key, child in node.items() if key != END)

def pattern_hits(words, patterns):
    root = {}
    for w in words:
        node = root
        for ch in w:
            node = node.setdefault(ch, {})
        node[END] = True
    return [1 if fits(root, p, 0) else 0 for p in patterns]
