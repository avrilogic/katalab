MOD = 1_000_000_007


def count_readings(digits):
    prev, cur = 1, 1  # readings of the first i - 1 and the first i digits
    for i, d in enumerate(digits):
        ways = cur if d != "0" else 0
        if i > 0 and 10 <= int(digits[i - 1 : i + 1]) <= 32:
            ways += prev
        prev, cur = cur, ways % MOD
    return cur
