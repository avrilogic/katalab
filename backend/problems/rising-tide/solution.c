#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Binary search over the minute, with a breadth-first search for "can the
 * boat cross at minute t?". */
static bool crosses(size_t rows, size_t cols, int64_t flat[rows][cols], int64_t t, bool *seen, size_t *queue) {
	size_t cells = rows * cols;
	if (flat[0][0] > t) {
		return false;
	}
	for (size_t i = 0; i < cells; i++) {
		seen[i] = false;
	}
	size_t head = 0, tail = 0;
	seen[0] = true;
	queue[tail++] = 0;
	while (head < tail) {
		size_t p = queue[head++], y = p / cols, x = p % cols;
		if (p == cells - 1) {
			return true;
		}
		size_t next[4];
		size_t k = 0;
		if (y + 1 < rows) {
			next[k++] = p + cols;
		}
		if (y > 0) {
			next[k++] = p - cols;
		}
		if (x + 1 < cols) {
			next[k++] = p + 1;
		}
		if (x > 0) {
			next[k++] = p - 1;
		}
		for (size_t i = 0; i < k; i++) {
			size_t q = next[i];
			if (!seen[q] && flat[q / cols][q % cols] <= t) {
				seen[q] = true;
				queue[tail++] = q;
			}
		}
	}
	return false;
}

int64_t earliest_crossing(size_t flat_rows, size_t flat_cols, int64_t flat[flat_rows][flat_cols]) {
	size_t cells = flat_rows * flat_cols;
	bool *seen = malloc(cells * sizeof *seen);
	size_t *queue = malloc(cells * sizeof *queue);
	if (seen == NULL || queue == NULL) {
		abort();
	}
	int64_t lo = 0, hi = 0;
	for (size_t p = 0; p < cells; p++) {
		if (flat[p / flat_cols][p % flat_cols] > hi) {
			hi = flat[p / flat_cols][p % flat_cols];
		}
	}
	while (lo < hi) {
		int64_t mid = lo + (hi - lo) / 2;
		if (crosses(flat_rows, flat_cols, flat, mid, seen, queue)) {
			hi = mid;
		} else {
			lo = mid + 1;
		}
	}
	free(seen);
	free(queue);
	return lo;
}
