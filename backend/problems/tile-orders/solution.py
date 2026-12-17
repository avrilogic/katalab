def all_orders(letters):
    rest, out = list(letters), []

    def place(depth):
        if depth == len(rest):
            out.append("".join(rest))
            return
        for i in range(depth, len(rest)):
            rest[depth], rest[i] = rest[i], rest[depth]
            place(depth + 1)
            rest[depth], rest[i] = rest[i], rest[depth]

    place(0)
    return out
