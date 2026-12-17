#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Binary search over the highest ramp, with a breadth-first search for
 * "is there a route with ramps up to limit?". */
static bool passable(size_t rows, size_t cols, int64_t h[rows][cols], int64_t limit, bool *seen, size_t *queue) {
	size_t cells = rows * cols;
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
			int64_t step = h[q / cols][q % cols] - h[y][x];
			if (!seen[q] && step <= limit && -step <= limit) {
				seen[q] = true;
				queue[tail++] = q;
			}
		}
	}
	return false;
}

int64_t least_steepness(size_t heights_rows, size_t heights_cols, int64_t heights[heights_rows][heights_cols]) {
	size_t cells = heights_rows * heights_cols;
	bool *seen = malloc(cells * sizeof *seen);
	size_t *queue = malloc(cells * sizeof *queue);
	if (seen == NULL || queue == NULL) {
		abort();
	}
	int64_t lo = 0, hi = 0;
	for (size_t p = 0; p < cells; p++) {
		if (heights[p / heights_cols][p % heights_cols] > hi) {
			hi = heights[p / heights_cols][p % heights_cols];
		}
	}
	while (lo < hi) {
		int64_t mid = lo + (hi - lo) / 2;
		if (passable(heights_rows, heights_cols, heights, mid, seen, queue)) {
			hi = mid;
		} else {
			lo = mid + 1;
		}
	}
	free(seen);
	free(queue);
	return lo;
}
