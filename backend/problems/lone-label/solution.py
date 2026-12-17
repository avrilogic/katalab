def lone_label(codes):
    ones = twos = 0
    for c in codes:
        ones = (ones ^ c) & ~twos
        twos = (twos ^ c) & ~ones
    return ones
