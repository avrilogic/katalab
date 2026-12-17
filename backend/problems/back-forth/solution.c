#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t count_endings(const int64_t *moves, size_t moves_len, int64_t target) {
	int64_t total = 0;
	for (size_t i = 0; i < moves_len; i++) {
		total += moves[i];
	}
	if (target > total || target < -total) {
		return 0;
	}
	int64_t width = 2 * total + 1;
	int64_t *ways = calloc((size_t)width, sizeof *ways);
	int64_t *after = calloc((size_t)width, sizeof *after);
	if (ways == NULL || after == NULL) {
		abort();
	}
	ways[total] = 1;
	for (size_t i = 0; i < moves_len; i++) {
		int64_t m = moves[i];
		memset(after, 0, (size_t)width * sizeof *after);
		for (int64_t p = 0; p < width; p++) {
			if (ways[p] == 0) {
				continue;
			}
			if (p + m < width) {
				after[p + m] += ways[p];
			}
			if (p - m >= 0) {
				after[p - m] += ways[p];
			}
		}
		int64_t *t = ways;
		ways = after;
		after = t;
	}
	int64_t result = ways[target + total];
	free(ways);
	free(after);
	return result;
}
