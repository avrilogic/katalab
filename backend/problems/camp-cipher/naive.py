def count_readings(digits):
    n, count = len(digits), 0
    stack = [0]  # every reading: how many digits it has read
    while stack:
        i = stack.pop()
        if i == n:
            count += 1
        elif digits[i] != "0":
            stack.append(i + 1)
            if i + 1 < n and 10 <= int(digits[i : i + 2]) <= 32:
                stack.append(i + 2)
    return count % 1_000_000_007
