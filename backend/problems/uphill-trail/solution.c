#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct square {
	int64_t height;
	size_t at;
};

static int higher_first(const void *a, const void *b) {
	int64_t x = ((const struct square *)a)->height, y = ((const struct square *)b)->height;
	return (y > x) - (y < x);
}

int64_t longest_trail(size_t heights_rows, size_t heights_cols, int64_t heights[heights_rows][heights_cols]) {
	size_t cells = heights_rows * heights_cols;
	if (cells == 0) {
		return 0;
	}
	struct square *order = malloc(cells * sizeof *order);
	int64_t *up = malloc(cells * sizeof *up);
	if (order == NULL || up == NULL) {
		abort();
	}
	for (size_t p = 0; p < cells; p++) {
		order[p] = (struct square){heights[p / heights_cols][p % heights_cols], p};
	}
	qsort(order, cells, sizeof *order, higher_first);
	int64_t best = 0;
	for (size_t k = 0; k < cells; k++) {
		size_t p = order[k].at, y = p / heights_cols, x = p % heights_cols;
		size_t next[4];
		size_t n = 0;
		if (y + 1 < heights_rows) {
			next[n++] = p + heights_cols;
		}
		if (y > 0) {
			next[n++] = p - heights_cols;
		}
		if (x + 1 < heights_cols) {
			next[n++] = p + 1;
		}
		if (x > 0) {
			next[n++] = p - 1;
		}
		up[p] = 1;
		for (size_t i = 0; i < n; i++) {
			size_t q = next[i];
			if (heights[q / heights_cols][q % heights_cols] > order[k].height && up[q] + 1 > up[p]) {
				up[p] = up[q] + 1;
			}
		}
		if (up[p] > best) {
			best = up[p];
		}
	}
	free(order);
	free(up);
	return best;
}
