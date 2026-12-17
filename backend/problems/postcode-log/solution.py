def distinct_codes(codes):
    out = []
    for c in codes:
        if not out or c != out[-1]:
            out.append(c)
    return out
