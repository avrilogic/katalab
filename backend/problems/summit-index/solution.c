#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t summit_index(const int64_t *heights, size_t heights_len) {
	size_t lo = 0, hi = heights_len - 1;
	while (lo < hi) {
		size_t mid = lo + (hi - lo) / 2;
		if (heights[mid] < heights[mid + 1]) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return (int64_t)lo;
}
