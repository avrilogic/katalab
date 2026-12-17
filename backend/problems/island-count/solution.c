#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t count_islands(size_t chart_rows, size_t chart_cols, int64_t chart[chart_rows][chart_cols]) {
	size_t cells = chart_rows * chart_cols;
	if (cells == 0) {
		return 0;
	}
	bool *seen = calloc(cells, sizeof *seen);
	size_t *stack = malloc(cells * sizeof *stack);
	if (seen == NULL || stack == NULL) {
		abort();
	}
	int64_t count = 0;
	for (size_t start = 0; start < cells; start++) {
		if (chart[start / chart_cols][start % chart_cols] != 1 || seen[start]) {
			continue;
		}
		count++;
		size_t top = 0;
		seen[start] = true;
		stack[top++] = start;
		while (top > 0) {
			size_t p = stack[--top], y = p / chart_cols, x = p % chart_cols;
			size_t next[4];
			size_t k = 0;
			if (y + 1 < chart_rows) {
				next[k++] = p + chart_cols;
			}
			if (y > 0) {
				next[k++] = p - chart_cols;
			}
			if (x + 1 < chart_cols) {
				next[k++] = p + 1;
			}
			if (x > 0) {
				next[k++] = p - 1;
			}
			for (size_t i = 0; i < k; i++) {
				size_t q = next[i];
				if (chart[q / chart_cols][q % chart_cols] == 1 && !seen[q]) {
					seen[q] = true;
					stack[top++] = q;
				}
			}
		}
	}
	free(seen);
	free(stack);
	return count;
}
