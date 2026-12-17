def seats_enough(capacity, groups, boards, rides):
    events = []
    for people, board, ride in zip(groups, boards, rides):
        events.append((board, people))
        events.append((board + ride, -people))
    load = 0
    for _, change in sorted(events):
        load += change
        if load > capacity:
            return False
    return True
