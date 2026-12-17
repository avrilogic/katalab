#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *after_flood(size_t tray_rows, size_t tray_cols, int64_t tray[tray_rows][tray_cols], size_t *out_rows,
					 size_t *out_cols) {
	size_t rows = tray_rows, cols = tray_rows ? tray_cols : 0;
	int64_t *out = malloc((rows * cols + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	bool first_row = false, first_col = false;
	for (size_t r = 0; r < rows; r++) {
		for (size_t c = 0; c < cols; c++) {
			out[r * cols + c] = tray[r][c];
		}
		first_col = first_col || tray[r][0] == 0;
	}
	for (size_t c = 0; c < cols; c++) {
		first_row = first_row || tray[0][c] == 0;
	}
	/* The first cell of a row or column marks it as flooded. */
	for (size_t r = 1; r < rows; r++) {
		for (size_t c = 1; c < cols; c++) {
			if (out[r * cols + c] == 0) {
				out[r * cols] = 0;
				out[c] = 0;
			}
		}
	}
	for (size_t r = 1; r < rows; r++) {
		for (size_t c = 1; c < cols; c++) {
			if (out[r * cols] == 0 || out[c] == 0) {
				out[r * cols + c] = 0;
			}
		}
	}
	for (size_t c = 0; first_row && c < cols; c++) {
		out[c] = 0;
	}
	for (size_t r = 0; first_col && r < rows; r++) {
		out[r * cols] = 0;
	}
	*out_rows = rows;
	*out_cols = cols;
	return out;
}
