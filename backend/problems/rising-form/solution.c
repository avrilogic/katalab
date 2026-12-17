#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t longest_rise(const int64_t *points, size_t points_len) {
	int64_t *tails = malloc((points_len + 1) * sizeof *tails);
	if (tails == NULL) {
		abort();
	}
	size_t len = 0;
	for (size_t i = 0; i < points_len; i++) {
		size_t lo = 0, hi = len;
		while (lo < hi) {
			size_t mid = lo + (hi - lo) / 2;
			if (tails[mid] < points[i]) {
				lo = mid + 1;
			} else {
				hi = mid;
			}
		}
		tails[lo] = points[i];
		if (lo == len) {
			len++;
		}
	}
	free(tails);
	return (int64_t)len;
}
