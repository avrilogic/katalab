#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t widest_xor(const int64_t *seeds, size_t seeds_len) {
	int64_t best = 0;
	for (size_t i = 0; i < seeds_len; i++) {
		for (size_t j = i + 1; j < seeds_len; j++) {
			if ((seeds[i] ^ seeds[j]) > best) {
				best = seeds[i] ^ seeds[j];
			}
		}
	}
	return best;
}
