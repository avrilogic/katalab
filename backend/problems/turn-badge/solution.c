#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *turn_right(size_t picture_rows, size_t picture_cols, int64_t picture[picture_rows][picture_cols], size_t *out_rows,
					size_t *out_cols) {
	size_t n = picture_rows;
	int64_t *out = malloc((n * n + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	for (size_t r = 0; r < n; r++) {
		for (size_t c = 0; c < n; c++) {
			out[c * n + (n - 1 - r)] = picture[r][c];
		}
	}
	*out_rows = n;
	*out_cols = n;
	return out;
}
