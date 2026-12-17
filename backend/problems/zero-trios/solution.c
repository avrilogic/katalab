#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static int by_value(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

int64_t neutral_trios(const int64_t *charges, size_t charges_len) {
	int64_t *c = malloc((charges_len + 1) * sizeof *c);
	if (c == NULL) {
		abort();
	}
	if (charges_len > 0) {
		memcpy(c, charges, charges_len * sizeof *c);
	}
	qsort(c, charges_len, sizeof *c, by_value);
	int64_t count = 0;
	for (size_t i = 0; i + 2 < charges_len; i++) {
		if (i > 0 && c[i] == c[i - 1]) {
			continue;
		}
		size_t lo = i + 1, hi = charges_len - 1;
		while (lo < hi) {
			int64_t sum = c[i] + c[lo] + c[hi];
			if (sum < 0) {
				lo++;
			} else if (sum > 0) {
				hi--;
			} else {
				count++;
				lo++;
				while (lo < hi && c[lo] == c[lo - 1]) {
					lo++;
				}
				hi--;
			}
		}
	}
	free(c);
	return count;
}
