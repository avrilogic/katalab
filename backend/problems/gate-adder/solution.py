MASK = 0xFFFFFFFF

def gate_add(a, b):
    a, b = a & MASK, b & MASK
    while b:
        a, b = (a ^ b) & MASK, ((a & b) << 1) & MASK
    return a if a <= 0x7FFFFFFF else ~(a ^ MASK)
