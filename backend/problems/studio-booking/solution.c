#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *add_booking(size_t blocks_rows, size_t blocks_cols, int64_t blocks[blocks_rows][blocks_cols], const int64_t *booking,
					 size_t booking_len, size_t *out_rows, size_t *out_cols) {
	(void)booking_len;
	int64_t *out = malloc((2 * blocks_rows + 2) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	int64_t start = booking[0], end = booking[1];
	size_t i = 0, n = 0;
	for (; i < blocks_rows && blocks[i][1] < start; i++, n++) {
		out[2 * n] = blocks[i][0];
		out[2 * n + 1] = blocks[i][1];
	}
	for (; i < blocks_rows && blocks[i][0] <= end; i++) {
		if (blocks[i][0] < start) {
			start = blocks[i][0];
		}
		if (blocks[i][1] > end) {
			end = blocks[i][1];
		}
	}
	out[2 * n] = start;
	out[2 * n + 1] = end;
	n++;
	for (; i < blocks_rows; i++, n++) {
		out[2 * n] = blocks[i][0];
		out[2 * n + 1] = blocks[i][1];
	}
	*out_rows = n;
	*out_cols = 2;
	return out;
}
