def lonely_sock(socks):
    x = 0
    for s in socks:
        x ^= s
    return x
