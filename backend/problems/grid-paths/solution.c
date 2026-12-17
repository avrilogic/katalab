#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t grid_paths(size_t floor_rows, size_t floor_cols, int64_t floor[floor_rows][floor_cols]) {
	if (floor_rows == 0 || floor_cols == 0) {
		return 0;
	}
	int64_t *row = calloc(floor_cols, sizeof *row);
	if (row == NULL) {
		abort();
	}
	row[0] = 1;
	for (size_t r = 0; r < floor_rows; r++) {
		for (size_t c = 0; c < floor_cols; c++) {
			if (floor[r][c] == 1) {
				row[c] = 0;
			} else if (c > 0) {
				row[c] += row[c - 1];
			}
		}
	}
	int64_t ways = row[floor_cols - 1];
	free(row);
	return ways;
}
