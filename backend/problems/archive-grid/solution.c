#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool has_box(size_t shelves_rows, size_t shelves_cols, int64_t shelves[shelves_rows][shelves_cols], int64_t wanted) {
	size_t lo = 0, hi = shelves_rows * shelves_cols;
	while (lo < hi) {
		size_t mid = lo + (hi - lo) / 2;
		int64_t v = shelves[mid / shelves_cols][mid % shelves_cols];
		if (v == wanted) {
			return true;
		}
		if (v < wanted) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return false;
}
