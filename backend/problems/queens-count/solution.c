#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t place(int64_t row, int64_t n, uint32_t cols, uint32_t down, uint32_t up) {
	if (row == n) {
		return 1;
	}
	uint32_t free = ~(cols | down | up) & ((1u << n) - 1u);
	int64_t total = 0;
	while (free != 0) {
		uint32_t bit = free & (~free + 1u);
		free -= bit;
		total += place(row + 1, n, cols | bit, (down | bit) << 1, (up | bit) >> 1);
	}
	return total;
}

int64_t peaceful_boards(int64_t n) {
	return place(0, n, 0, 0, 0);
}
