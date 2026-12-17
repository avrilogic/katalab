#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t gate_add(int64_t a, int64_t b) {
	/* Unsigned, because shifting a negative number left is undefined. */
	uint64_t x = (uint64_t)a, y = (uint64_t)b;
	while (y != 0) {
		uint64_t carry = (x & y) << 1;
		x ^= y;
		y = carry;
	}
	return (int64_t)x;
}
