#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t ways(const int64_t *coins, size_t n, size_t i, int64_t left) {
	if (left == 0) {
		return 1;
	}
	if (left < 0 || i == n) {
		return 0;
	}
	return ways(coins, n, i + 1, left - coins[i]) + ways(coins, n, i + 1, left);
}

int64_t change_ways(const int64_t *coins, size_t coins_len, int64_t amount) {
	return ways(coins, coins_len, 0, amount);
}
