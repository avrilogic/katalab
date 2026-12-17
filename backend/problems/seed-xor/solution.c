#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#define BITS 40

int64_t widest_xor(const int64_t *seeds, size_t seeds_len) {
	uint32_t (*next)[2] = calloc(seeds_len * BITS + 1, sizeof *next); /* 0 is the root and means "none" */
	if (next == NULL) {
		abort();
	}
	uint32_t nodes = 1;
	int64_t best = 0;
	for (size_t i = 0; i < seeds_len; i++) {
		int64_t s = seeds[i];
		if (i > 0) {
			uint32_t node = 0;
			int64_t got = 0;
			for (int bit = BITS - 1; bit >= 0; bit--) {
				int want = (int)((s >> bit) & 1) ^ 1;
				if (next[node][want] != 0) {
					got |= (int64_t)1 << bit;
					node = next[node][want];
				} else {
					node = next[node][want ^ 1];
				}
			}
			if (got > best) {
				best = got;
			}
		}
		uint32_t node = 0;
		for (int bit = BITS - 1; bit >= 0; bit--) {
			int b = (int)((s >> bit) & 1);
			if (next[node][b] == 0) {
				next[node][b] = nodes++;
			}
			node = next[node][b];
		}
	}
	free(next);
	return best;
}
