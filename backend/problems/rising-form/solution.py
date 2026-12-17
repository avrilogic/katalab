from bisect import bisect_left


def longest_rise(points):
    tails = []  # tails[k]: lowest end of a rising chain of length k + 1
    for p in points:
        i = bisect_left(tails, p)
        if i == len(tails):
            tails.append(p)
        else:
            tails[i] = p
    return len(tails)
