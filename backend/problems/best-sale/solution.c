#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_profit(const int64_t *prices, size_t prices_len) {
	int64_t best = 0;
	for (size_t i = 0, low = 0; i < prices_len; i++) {
		if (prices[i] - prices[low] > best) {
			best = prices[i] - prices[low];
		}
		if (prices[i] < prices[low]) {
			low = i;
		}
	}
	return best;
}
