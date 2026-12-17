def remaining_carts(carts):
    stack = []
    for c in carts:
        alive = True
        while alive and c < 0 and stack and stack[-1] > 0:
            east = stack[-1]
            if east <= -c:
                stack.pop()
            if east >= -c:
                alive = False
        if alive:
            stack.append(c)
    return stack
