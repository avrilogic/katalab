def paper_multiply(a, b):
    digits = [0] * (len(a) + len(b))
    for i in range(len(a) - 1, -1, -1):
        for j in range(len(b) - 1, -1, -1):
            total = digits[i + j + 1] + int(a[i]) * int(b[j])
            digits[i + j + 1] = total % 10
            digits[i + j] += total // 10
    text = "".join(map(str, digits)).lstrip("0")
    return text or "0"
