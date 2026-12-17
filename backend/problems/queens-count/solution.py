def peaceful_boards(n):
    def place(row, cols, down, up):
        if row == n:
            return 1
        total = 0
        free = ~(cols | down | up) & ((1 << n) - 1)
        while free:
            bit = free & -free
            free -= bit
            total += place(row + 1, cols | bit, (down | bit) << 1, (up | bit) >> 1)
        return total
    return place(0, 0, 0, 0)
