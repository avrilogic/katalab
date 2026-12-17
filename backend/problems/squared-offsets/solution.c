#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *sorted_squares(const int64_t *offsets, size_t offsets_len, size_t *out_len) {
	int64_t *out = malloc((offsets_len + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	size_t lo = 0, hi = offsets_len;
	for (size_t at = offsets_len; at > 0; at--) {
		int64_t a = offsets[lo] * offsets[lo], b = offsets[hi - 1] * offsets[hi - 1];
		if (a > b) {
			out[at - 1] = a;
			lo++;
		} else {
			out[at - 1] = b;
			hi--;
		}
	}
	*out_len = offsets_len;
	return out;
}
