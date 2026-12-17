#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int compare(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

bool has_repeat(const int64_t *badges, size_t badges_len) {
	if (badges_len < 2) {
		return false;
	}
	int64_t *copy = malloc(badges_len * sizeof *copy);
	if (copy == NULL) {
		abort();
	}
	for (size_t i = 0; i < badges_len; i++) {
		copy[i] = badges[i];
	}
	qsort(copy, badges_len, sizeof *copy, compare);
	bool found = false;
	for (size_t i = 1; i < badges_len && !found; i++) {
		found = copy[i] == copy[i - 1];
	}
	free(copy);
	return found;
}
