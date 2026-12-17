#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t cheapest_plate(const int64_t *prices, size_t prices_len) {
	size_t lo = 0, hi = prices_len - 1;
	while (lo < hi) {
		size_t mid = lo + (hi - lo) / 2;
		if (prices[mid] > prices[hi]) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return prices[lo];
}
