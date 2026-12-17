#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int by_start(const void *a, const void *b) {
	const int64_t *x = a, *y = b;
	return (x[0] > y[0]) - (x[0] < y[0]);
}

bool all_fit(const int64_t *starts, size_t starts_len, const int64_t *lengths, size_t lengths_len) {
	(void)lengths_len;
	int64_t (*slots)[2] = malloc((starts_len + 1) * sizeof *slots);
	if (slots == NULL) {
		abort();
	}
	for (size_t i = 0; i < starts_len; i++) {
		slots[i][0] = starts[i];
		slots[i][1] = starts[i] + lengths[i];
	}
	qsort(slots, starts_len, sizeof *slots, by_start);
	bool fits = true;
	for (size_t i = 1; i < starts_len && fits; i++) {
		fits = slots[i - 1][1] <= slots[i][0];
	}
	free(slots);
	return fits;
}
