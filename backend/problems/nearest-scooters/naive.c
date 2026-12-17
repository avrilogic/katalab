#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *nearest_scooters(const int64_t *xs, size_t xs_len, const int64_t *ys, size_t ys_len, int64_t k,
                          size_t *out_len) {
	(void)ys_len;
	int64_t *out = malloc(((size_t)k + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	*out_len = 0;
	for (size_t i = 0; i < xs_len; i++) {
		int64_t di = xs[i] * xs[i] + ys[i] * ys[i], closer = 0;
		for (size_t j = 0; j < xs_len; j++) {
			int64_t dj = xs[j] * xs[j] + ys[j] * ys[j];
			if (dj < di || (dj == di && j < i)) {
				closer++;
			}
		}
		if (closer < k) {
			out[(*out_len)++] = (int64_t)i;
		}
	}
	return out;
}
