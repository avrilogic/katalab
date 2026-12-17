#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool fits_rules(size_t grid_rows, size_t grid_cols, int64_t grid[grid_rows][grid_cols]) {
	unsigned rows[9] = {0}, cols[9] = {0}, boxes[9] = {0};
	for (size_t r = 0; r < grid_rows; r++) {
		for (size_t c = 0; c < grid_cols; c++) {
			if (grid[r][c] == 0) {
				continue;
			}
			unsigned bit = 1u << (unsigned)grid[r][c];
			size_t b = r / 3 * 3 + c / 3;
			if ((rows[r] | cols[c] | boxes[b]) & bit) {
				return false;
			}
			rows[r] |= bit;
			cols[c] |= bit;
			boxes[b] |= bit;
		}
	}
	return true;
}
