#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *distinct_codes(const int64_t *codes, size_t codes_len, size_t *out_len) {
	int64_t *out = malloc((codes_len + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	size_t k = 0;
	for (size_t i = 0; i < codes_len; i++) {
		if (k == 0 || codes[i] != out[k - 1]) {
			out[k++] = codes[i];
		}
	}
	*out_len = k;
	return out;
}
