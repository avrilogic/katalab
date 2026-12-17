def fewest_cancellations(bookings):
    kept, end = 0, None
    for start, stop in sorted(bookings, key=lambda b: b[1]):
        if end is None or start >= end:
            kept += 1
            end = stop
    return len(bookings) - kept
