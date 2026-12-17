def seats_enough(capacity, groups, boards, rides):
    for b in boards:
        load = 0
        for people, board, ride in zip(groups, boards, rides):
            if board <= b < board + ride:
                load += people
        if load > capacity:
            return False
    return True
