#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_profit(const int64_t *prices, size_t prices_len) {
	int64_t best = 0;
	for (size_t i = 0; i < prices_len; i++) {
		for (size_t j = i + 1; j < prices_len; j++) {
			if (prices[j] - prices[i] > best) {
				best = prices[j] - prices[i];
			}
		}
	}
	return best;
}
