def fewest_coins(coins, amount):
    none = amount + 1
    fewest = [0] + [none] * amount
    for a in range(1, amount + 1):
        for c in coins:
            if c <= a and fewest[a - c] + 1 < fewest[a]:
                fewest[a] = fewest[a - c] + 1
    return -1 if fewest[amount] == none else fewest[amount]
