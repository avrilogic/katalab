#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t slowest_pace(const int64_t *piles, size_t piles_len, int64_t hours) {
	int64_t lo = 1, hi = 1;
	for (size_t i = 0; i < piles_len; i++) {
		if (piles[i] > hi) {
			hi = piles[i];
		}
	}
	while (lo < hi) {
		int64_t k = lo + (hi - lo) / 2, needed = 0;
		for (size_t i = 0; i < piles_len; i++) {
			needed += (piles[i] + k - 1) / k;
		}
		if (needed <= hours) {
			hi = k;
		} else {
			lo = k + 1;
		}
	}
	return lo;
}
