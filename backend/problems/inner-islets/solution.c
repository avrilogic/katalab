#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static void fill(size_t rows, size_t cols, int64_t photo[rows][cols], bool *seen, size_t *stack, size_t start) {
	size_t top = 0;
	seen[start] = true;
	stack[top++] = start;
	while (top > 0) {
		size_t p = stack[--top], y = p / cols, x = p % cols;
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
			if (photo[q / cols][q % cols] == 1 && !seen[q]) {
				seen[q] = true;
				stack[top++] = q;
			}
		}
	}
}

int64_t inner_islets(size_t photo_rows, size_t photo_cols, int64_t photo[photo_rows][photo_cols]) {
	size_t rows = photo_rows, cols = photo_cols, cells = rows * cols;
	if (cells == 0) {
		return 0;
	}
	bool *seen = calloc(cells, sizeof *seen);
	size_t *stack = malloc(cells * sizeof *stack);
	if (seen == NULL || stack == NULL) {
		abort();
	}
	for (size_t p = 0; p < cells; p++) {
		size_t y = p / cols, x = p % cols;
		bool on_edge = y == 0 || y == rows - 1 || x == 0 || x == cols - 1;
		if (on_edge && photo[y][x] == 1 && !seen[p]) {
			fill(rows, cols, photo, seen, stack, p);
		}
	}
	int64_t count = 0;
	for (size_t p = 0; p < cells; p++) {
		if (photo[p / cols][p % cols] == 1 && !seen[p]) {
			count++;
			fill(rows, cols, photo, seen, stack, p);
		}
	}
	free(seen);
	free(stack);
	return count;
}
