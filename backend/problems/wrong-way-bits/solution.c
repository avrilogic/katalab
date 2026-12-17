#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t reverse_bits(int64_t n) {
	uint64_t in = (uint64_t)n, result = 0;
	for (int i = 0; i < 32; i++) {
		result = (result << 1) | (in & 1);
		in >>= 1;
	}
	return (int64_t)result;
}
