def change_ways(coins, amount):
    coins = sorted(coins, reverse=True)
    def ways(i, left):
        if left == 0:
            return 1  # every coin that is left stays out
        if left < 0 or i == len(coins):
            return 0
        return ways(i + 1, left - coins[i]) + ways(i + 1, left)
    return ways(0, amount)
