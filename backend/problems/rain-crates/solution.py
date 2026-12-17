def trapped_water(stacks):
    lo, hi = 0, len(stacks) - 1
    left = right = water = 0
    while lo < hi:
        if stacks[lo] < stacks[hi]:
            left = max(left, stacks[lo])
            water += left - stacks[lo]
            lo += 1
        else:
            right = max(right, stacks[hi])
            water += right - stacks[hi]
            hi -= 1
    return water
