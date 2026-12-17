def count_stretches(changes, gain):
    total = 0
    for i in range(len(changes)):
        running = 0
        for c in changes[i:]:
            running += c
            if running == gain:
                total += 1
    return total
