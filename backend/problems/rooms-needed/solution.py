def rooms_needed(bookings):
    events = sorted([(s, 1) for s, _ in bookings] + [(e, -1) for _, e in bookings])
    best = running = 0
    for _, change in events:
        running += change
        best = max(best, running)
    return best
