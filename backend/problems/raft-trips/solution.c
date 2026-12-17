#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static int by_value(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

int64_t fewest_rafts(const int64_t *weights, size_t weights_len, int64_t limit) {
	int64_t *w = malloc((weights_len + 1) * sizeof *w);
	if (w == NULL) {
		abort();
	}
	if (weights_len > 0) {
		memcpy(w, weights, weights_len * sizeof *w);
	}
	qsort(w, weights_len, sizeof *w, by_value);
	int64_t rafts = 0;
	size_t lo = 0, hi = weights_len;
	while (lo < hi) {
		if (lo < hi - 1 && w[lo] + w[hi - 1] <= limit) {
			lo++;
		}
		hi--;
		rafts++;
	}
	free(w);
	return rafts;
}
