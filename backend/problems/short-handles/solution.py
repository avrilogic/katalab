COUNT = "#"  # how many names pass through a node

def mention_lengths(names):
    root = {}
    for name in names:
        node = root
        for ch in name:
            node = node.setdefault(ch, {COUNT: 0})
            node[COUNT] += 1
    out = []
    for name in names:
        node, length = root, 0
        for ch in name:
            node = node[ch]
            length += 1
            if node[COUNT] == 1:
                break
        out.append(length)
    return out
