def reverse_digits(x):
    rest, result = abs(x), 0
    while rest:
        result = result * 10 + rest % 10
        rest //= 10
    if x < 0:
        result = -result
    return result if -2**31 <= result <= 2**31 - 1 else 0
