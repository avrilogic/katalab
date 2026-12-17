#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Marks in seen every square whose water reaches the river of the squares
 * already in the stack, by climbing from them. */
static void climb(size_t rows, size_t cols, int64_t h[rows][cols], bool *seen, size_t *stack, size_t top) {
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
			if (!seen[q] && h[q / cols][q % cols] >= h[y][x]) {
				seen[q] = true;
				stack[top++] = q;
			}
		}
	}
}

int64_t both_rivers(size_t heights_rows, size_t heights_cols, int64_t heights[heights_rows][heights_cols]) {
	size_t rows = heights_rows, cols = heights_cols, cells = rows * cols;
	if (cells == 0) {
		return 0;
	}
	bool *wend = calloc(cells, sizeof *wend), *ost = calloc(cells, sizeof *ost);
	size_t *stack = malloc(cells * sizeof *stack);
	if (wend == NULL || ost == NULL || stack == NULL) {
		abort();
	}
	size_t top = 0;
	for (size_t p = 0; p < cells; p++) {
		if (p / cols == 0 || p % cols == 0) {
			wend[p] = true;
			stack[top++] = p;
		}
	}
	climb(rows, cols, heights, wend, stack, top);
	top = 0;
	for (size_t p = 0; p < cells; p++) {
		if (p / cols == rows - 1 || p % cols == cols - 1) {
			ost[p] = true;
			stack[top++] = p;
		}
	}
	climb(rows, cols, heights, ost, stack, top);
	int64_t count = 0;
	for (size_t p = 0; p < cells; p++) {
		if (wend[p] && ost[p]) {
			count++;
		}
	}
	free(wend);
	free(ost);
	free(stack);
	return count;
}
