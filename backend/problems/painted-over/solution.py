MOD = 1_000_000_007


def count_keepings(banner, word):
    ways = [1] + [0] * len(word)  # ways[j]: ways to keep the first j letters of word
    for ch in banner:
        for j in range(len(word), 0, -1):
            if word[j - 1] == ch:
                ways[j] = (ways[j] + ways[j - 1]) % MOD
    return ways[len(word)]
