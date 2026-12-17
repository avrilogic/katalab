def splice_cost(ropes):
    piece = list(ropes)
    cost = 0
    while len(piece) > 1:
        a = piece.pop(piece.index(min(piece)))
        b = piece.pop(piece.index(min(piece)))
        cost += a + b
        piece.append(a + b)
    return cost
