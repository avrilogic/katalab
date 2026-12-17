#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *window_peaks(const int64_t *waves, size_t waves_len, int64_t k, size_t *out_len) {
	size_t span = (size_t)k, count = waves_len - span + 1;
	int64_t *out = malloc(count * sizeof *out);
	size_t *window = malloc(waves_len * sizeof *window);
	if (out == NULL || window == NULL) {
		abort();
	}
	size_t front = 0, back = 0, n = 0;
	for (size_t i = 0; i < waves_len; i++) {
		while (back > front && waves[window[back - 1]] <= waves[i]) {
			back--;
		}
		window[back++] = i;
		if (window[front] + span <= i) {
			front++;
		}
		if (i + 1 >= span) {
			out[n++] = waves[window[front]];
		}
	}
	free(window);
	*out_len = n;
	return out;
}
