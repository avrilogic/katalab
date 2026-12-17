def trapped_water(stacks):
    water = 0
    for i, s in enumerate(stacks):
        water += min(max(stacks[: i + 1]), max(stacks[i:])) - s
    return water
