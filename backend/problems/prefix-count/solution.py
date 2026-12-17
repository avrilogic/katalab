def count_prefixes(words, prefixes):
    root = {}
    for w in words:
        node = root
        for c in w:
            node = node.setdefault(c, {})
            node["#"] = node.get("#", 0) + 1
    out = []
    for p in prefixes:
        node = root
        for c in p:
            node = node.get(c)
            if node is None:
                break
        out.append(len(words) if p == "" else (node or {}).get("#", 0))
    return out
