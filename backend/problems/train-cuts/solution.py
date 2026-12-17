def cut_train(wagons):
    last = {c: i for i, c in enumerate(wagons)}
    parts, start, end = [], 0, 0
    for i, c in enumerate(wagons):
        end = max(end, last[c])
        if i == end:
            parts.append(end - start + 1)
            start = i + 1
    return parts
