#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static int by_value(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

int64_t median_total(const int64_t *guesses, size_t guesses_len) {
	int64_t *sorted = malloc((guesses_len + 1) * sizeof *sorted);
	if (sorted == NULL) {
		abort();
	}
	int64_t total = 0;
	for (size_t m = 1; m <= guesses_len; m++) {
		memcpy(sorted, guesses, m * sizeof *sorted);
		qsort(sorted, m, sizeof *sorted, by_value);
		total += sorted[(m - 1) / 2];
	}
	free(sorted);
	return total;
}
