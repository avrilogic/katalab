def mirror_cuts(ribbon):
    def ways(i):
        if i == len(ribbon):
            return 1
        total = 0
        for j in range(i + 1, len(ribbon) + 1):
            piece = ribbon[i:j]
            if piece == piece[::-1]:
                total += ways(j)
        return total

    return ways(0)
