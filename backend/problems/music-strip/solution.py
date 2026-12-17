def count_snippets(strip):
    child = {}  # (node, note) -> node of the suffix trie; 0 is the root
    nodes = 1
    for i in range(len(strip)):
        node = 0
        for note in strip[i:]:
            key = (node, note)
            if key not in child:
                child[key] = nodes
                nodes += 1
            node = child[key]
    return nodes - 1
