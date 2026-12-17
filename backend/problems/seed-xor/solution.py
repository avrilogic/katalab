BITS = 40

def widest_xor(seeds):
    # The trie, one level at a time: the nodes at depth d are the different
    # prefixes of d bits. Decide the xor bit by bit from the top: keep a 1
    # if two prefixes of this length differ by the best so far plus a 1.
    if len(seeds) < 2:
        return 0
    best = 0
    for bit in range(BITS - 1, -1, -1):
        prefixes = {s >> bit for s in seeds}
        want = best << 1 | 1
        best = want if any(want ^ p in prefixes for p in prefixes) else best << 1
    return best
