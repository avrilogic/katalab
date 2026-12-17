#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t largest_side(int64_t tiles) {
	int64_t lo = 0, hi = tiles;
	while (lo < hi) {
		int64_t mid = lo + (hi - lo + 1) / 2;
		if (mid <= tiles / mid) {
			lo = mid;
		} else {
			hi = mid - 1;
		}
	}
	return lo;
}
