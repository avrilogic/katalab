def shorten(stems, sentence):
    trie = {}
    for s in stems:
        node = trie
        for c in s:
            node = node.setdefault(c, {})
        node["$"] = True
    out = []
    for w in sentence.split(" "):
        node, cut = trie, None
        for i, c in enumerate(w):
            node = node.get(c)
            if node is None:
                break
            if "$" in node:
                cut = w[: i + 1]
                break
        out.append(cut or w)
    return " ".join(out)
