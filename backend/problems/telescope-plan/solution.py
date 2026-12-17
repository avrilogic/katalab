def all_fit(starts, lengths):
    slots = sorted(zip(starts, lengths))
    for (start, length), (following, _) in zip(slots, slots[1:]):
        if start + length > following:
            return False
    return True
