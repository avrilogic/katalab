def stair_ways(steps):
    here, ahead = 1, 1
    for _ in range(steps):
        here, ahead = ahead, here + ahead
    return here
