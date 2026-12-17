#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_bypass(const int64_t *gains, size_t gains_len) {
	size_t best = 0;
	int64_t best_gain = 0;
	for (size_t i = 0; i < gains_len; i++) {
		int64_t gain = 1;
		for (size_t j = 0; j < gains_len; j++) {
			if (j != i) {
				gain *= gains[j];
			}
		}
		if (i == 0 || gain > best_gain) {
			best = i;
			best_gain = gain;
		}
	}
	return (int64_t)best;
}
