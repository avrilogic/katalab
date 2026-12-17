#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t larger(int64_t a, int64_t b) {
	return a > b ? a : b;
}

int64_t best_with_rest(const int64_t *prices, size_t prices_len) {
	if (prices_len == 0) {
		return 0;
	}
	int64_t hold = -prices[0], sold = 0, rest = 0;
	for (size_t i = 1; i < prices_len; i++) {
		int64_t h = larger(hold, rest - prices[i]), s = hold + prices[i];
		rest = larger(rest, sold);
		hold = h;
		sold = s;
	}
	return larger(sold, rest);
}
