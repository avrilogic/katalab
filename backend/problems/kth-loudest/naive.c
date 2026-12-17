#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t kth_loudest(const int64_t *levels, size_t levels_len, int64_t k) {
	int64_t *rest = malloc((levels_len + 1) * sizeof *rest);
	if (rest == NULL) {
		abort();
	}
	memcpy(rest, levels, levels_len * sizeof *rest);
	size_t n = levels_len;
	for (int64_t round = 1; round < k; round++) {
		size_t at = 0;
		for (size_t i = 1; i < n; i++) {
			if (rest[i] > rest[at]) {
				at = i;
			}
		}
		rest[at] = rest[--n];
	}
	int64_t best = rest[0];
	for (size_t i = 1; i < n; i++) {
		if (rest[i] > best) {
			best = rest[i];
		}
	}
	free(rest);
	return best;
}
