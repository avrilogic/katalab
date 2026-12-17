#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *tour_order(size_t cases_rows, size_t cases_cols, int64_t cases[cases_rows][cases_cols], size_t *out_len) {
	int64_t *out = malloc((cases_rows * cases_cols + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	size_t n = 0;
	/* Signed borders: right and bottom may drop below 0. */
	int64_t top = 0, bottom = (int64_t)cases_rows - 1, left = 0, right = (int64_t)cases_cols - 1;
	while (top <= bottom && left <= right) {
		for (int64_t c = left; c <= right; c++) {
			out[n++] = cases[top][c];
		}
		top++;
		for (int64_t r = top; r <= bottom; r++) {
			out[n++] = cases[r][right];
		}
		right--;
		if (top <= bottom) {
			for (int64_t c = right; c >= left; c--) {
				out[n++] = cases[bottom][c];
			}
			bottom--;
		}
		if (left <= right) {
			for (int64_t r = bottom; r >= top; r--) {
				out[n++] = cases[r][left];
			}
			left++;
		}
	}
	*out_len = n;
	return out;
}
