def sorted_squares(offsets):
    out = [0] * len(offsets)
    lo, hi = 0, len(offsets) - 1
    for at in range(len(out) - 1, -1, -1):
        a, b = offsets[lo] ** 2, offsets[hi] ** 2
        if a > b:
            out[at] = a
            lo += 1
        else:
            out[at] = b
            hi -= 1
    return out
