#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *lamp_table(int64_t n, size_t *out_len) {
	size_t size = (size_t)n + 1;
	int64_t *counts = malloc(size * sizeof *counts);
	if (counts == NULL) {
		abort();
	}
	counts[0] = 0;
	for (size_t i = 1; i < size; i++) {
		counts[i] = counts[i >> 1] + (int64_t)(i & 1);
	}
	*out_len = size;
	return counts;
}
