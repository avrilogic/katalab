#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *window_peaks(const int64_t *waves, size_t waves_len, int64_t k, size_t *out_len) {
	size_t span = (size_t)k, count = waves_len - span + 1;
	int64_t *out = malloc(count * sizeof *out);
	if (out == NULL) {
		abort();
	}
	for (size_t i = 0; i < count; i++) {
		int64_t top = waves[i];
		for (size_t j = i + 1; j < i + span; j++) {
			if (waves[j] > top) {
				top = waves[j];
			}
		}
		out[i] = top;
	}
	*out_len = count;
	return out;
}
