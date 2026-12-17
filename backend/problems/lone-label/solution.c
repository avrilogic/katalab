#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t lone_label(const int64_t *codes, size_t codes_len) {
	uint64_t ones = 0, twos = 0;
	for (size_t i = 0; i < codes_len; i++) {
		uint64_t c = (uint64_t)codes[i];
		ones = (ones ^ c) & ~twos;
		twos = (twos ^ c) & ~ones;
	}
	return (int64_t)ones;
}
