def start_station(charge, drain):
    if sum(charge) < sum(drain):
        return -1
    start = tank = 0
    for i in range(len(charge)):
        tank += charge[i] - drain[i]
        if tank < 0:
            start, tank = i + 1, 0
    return start
