from fractions import Fraction

def convoys(finish, starts, speeds):
    count, lead = 0, None
    for start, speed in sorted(zip(starts, speeds), reverse=True):
        arrival = Fraction(finish - start, speed)
        if lead is None or arrival > lead:
            count += 1
            lead = arrival
    return count
