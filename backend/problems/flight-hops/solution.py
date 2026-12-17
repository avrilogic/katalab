def cheapest_trip(n, flights, origin, target, stops):
    far = float("inf")
    price = [far] * n
    price[origin] = 0
    for _ in range(stops + 1):
        nxt = price[:]
        for a, b, p in flights:
            if price[a] + p < nxt[b]:
                nxt[b] = price[a] + p
        price = nxt
    return -1 if price[target] == far else price[target]
