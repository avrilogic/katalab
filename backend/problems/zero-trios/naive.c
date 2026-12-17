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
	size_t n = charges_len;
	for (size_t i = 0; i < n; i++) {
		if (i > 0 && c[i] == c[i - 1]) {
			continue;
		}
		for (size_t j = i + 1; j < n; j++) {
			if (j > i + 1 && c[j] == c[j - 1]) {
				continue;
			}
			for (size_t k = j + 1; k < n; k++) {
				if (k > j + 1 && c[k] == c[k - 1]) {
					continue;
				}
				if (c[i] + c[j] + c[k] == 0) {
					count++;
				}
			}
		}
	}
	free(c);
	return count;
}
