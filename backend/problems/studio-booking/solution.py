def add_booking(blocks, booking):
    start, end = booking
    out, i = [], 0
    while i < len(blocks) and blocks[i][1] < start:
        out.append(blocks[i])
        i += 1
    while i < len(blocks) and blocks[i][0] <= end:
        start = min(start, blocks[i][0])
        end = max(end, blocks[i][1])
        i += 1
    out.append([start, end])
    out.extend(blocks[i:])
    return out
