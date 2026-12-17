#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t fewest_rafts(const int64_t *weights, size_t weights_len, int64_t limit) {
	bool *gone = calloc(weights_len + 1, sizeof *gone);
	if (gone == NULL) {
		abort();
	}
	int64_t rafts = 0;
	for (size_t left = weights_len; left > 0; rafts++) {
		size_t heavy = weights_len, light = weights_len;
		for (size_t i = 0; i < weights_len; i++) {
			if (!gone[i] && (heavy == weights_len || weights[i] > weights[heavy])) {
				heavy = i;
			}
		}
		gone[heavy] = true;
		left--;
		for (size_t i = 0; i < weights_len; i++) {
			if (!gone[i] && (light == weights_len || weights[i] < weights[light])) {
				light = i;
			}
		}
		if (light < weights_len && weights[heavy] + weights[light] <= limit) {
			gone[light] = true;
			left--;
		}
	}
	free(gone);
	return rafts;
}
