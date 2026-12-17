def neutral_trios(charges):
    c = sorted(charges)
    n, count = len(c), 0
    for i in range(n - 2):
        if i > 0 and c[i] == c[i - 1]:
            continue
        lo, hi = i + 1, n - 1
        while lo < hi:
            total = c[i] + c[lo] + c[hi]
            if total < 0:
                lo += 1
            elif total > 0:
                hi -= 1
            else:
                count += 1
                lo += 1
                while lo < hi and c[lo] == c[lo - 1]:
                    lo += 1
                hi -= 1
    return count
