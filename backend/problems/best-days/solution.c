#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_days(const int64_t *balance, size_t balance_len, int64_t k) {
	size_t span = (size_t)k;
	int64_t total = 0;
	for (size_t i = 0; i < span; i++) {
		total += balance[i];
	}
	int64_t best = total;
	for (size_t i = span; i < balance_len; i++) {
		total += balance[i] - balance[i - span];
		if (total > best) {
			best = total;
		}
	}
	return best;
}
