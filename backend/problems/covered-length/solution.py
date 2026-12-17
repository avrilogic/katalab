def painted_length(strokes):
    total, end = 0, None
    for start, stop in sorted(strokes):
        if end is None or start > end:
            total += stop - start
            end = stop
        elif stop > end:
            total += stop - end
            end = stop
    return total
