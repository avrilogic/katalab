def stack_log(ops, weights):
    lightest, out = [], []
    for op, w in zip(ops, weights):
        if op == "push":
            lightest.append(min(w, lightest[-1]) if lightest else w)
        elif op == "pop":
            lightest.pop()
        else:
            out.append(lightest[-1])
    return out
