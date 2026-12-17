#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int by_value(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

struct song {
	int64_t id, count;
};

static int by_count(const void *a, const void *b) {
	const struct song *x = a, *y = b;
	return (y->count > x->count) - (y->count < x->count);
}

int64_t *most_requested(const int64_t *requests, size_t requests_len, int64_t k, size_t *out_len) {
	int64_t *sorted = malloc((requests_len + 1) * sizeof *sorted);
	struct song *songs = malloc((requests_len + 1) * sizeof *songs);
	int64_t *out = malloc(((size_t)k + 1) * sizeof *out);
	if (sorted == NULL || songs == NULL || out == NULL) {
		abort();
	}
	for (size_t i = 0; i < requests_len; i++) {
		sorted[i] = requests[i];
	}
	qsort(sorted, requests_len, sizeof *sorted, by_value);
	size_t m = 0;
	for (size_t i = 0; i < requests_len; i++) {
		if (m > 0 && songs[m - 1].id == sorted[i]) {
			songs[m - 1].count++;
		} else {
			songs[m].id = sorted[i];
			songs[m].count = 1;
			m++;
		}
	}
	qsort(songs, m, sizeof *songs, by_count);
	for (size_t i = 0; i < (size_t)k; i++) {
		out[i] = songs[i].id;
	}
	free(sorted);
	free(songs);
	*out_len = (size_t)k;
	return out;
}
