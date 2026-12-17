#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t narrowest_total(const int64_t *starts, size_t starts_len, const int64_t *widths, size_t widths_len,
						const int64_t *swimmers, size_t swimmers_len) {
	(void)widths_len;
	int64_t total = 0;
	for (size_t k = 0; k < swimmers_len; k++) {
		int64_t q = swimmers[k], best = -1;
		for (size_t i = 0; i < starts_len; i++) {
			if (starts[i] <= q && q < starts[i] + widths[i] && (best == -1 || widths[i] < best)) {
				best = widths[i];
			}
		}
		total += best;
	}
	return total;
}
