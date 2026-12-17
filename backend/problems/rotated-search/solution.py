def find_seat(seats, wanted):
    lo, hi = 0, len(seats) - 1
    while lo <= hi:
        mid = (lo + hi) // 2
        if seats[mid] == wanted:
            return mid
        if seats[lo] <= seats[mid]:
            if seats[lo] <= wanted < seats[mid]:
                hi = mid - 1
            else:
                lo = mid + 1
        else:
            if seats[mid] < wanted <= seats[hi]:
                lo = mid + 1
            else:
                hi = mid - 1
    return -1
