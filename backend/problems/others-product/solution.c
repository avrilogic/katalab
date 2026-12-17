#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_bypass(const int64_t *gains, size_t gains_len) {
	int64_t *left = malloc((gains_len + 1) * sizeof *left);
	if (left == NULL) {
		abort();
	}
	left[0] = 1;
	for (size_t i = 1; i < gains_len; i++) {
		left[i] = left[i - 1] * gains[i - 1];
	}
	size_t best = 0;
	int64_t best_gain = 0, right = 1;
	for (size_t i = gains_len; i > 0; i--) {
		int64_t gain = left[i - 1] * right;
		if (i == gains_len || gain >= best_gain) {
			best = i - 1;
			best_gain = gain;
		}
		right *= gains[i - 1];
	}
	free(left);
	return (int64_t)best;
}
