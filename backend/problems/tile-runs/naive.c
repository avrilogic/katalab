#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool all_in_runs(const int64_t *tiles, size_t tiles_len, int64_t w) {
	int64_t *rest = malloc((tiles_len + 1) * sizeof *rest);
	if (rest == NULL) {
		abort();
	}
	if (tiles_len > 0) {
		memcpy(rest, tiles, tiles_len * sizeof *rest);
	}
	size_t n = tiles_len;
	bool ok = true;
	while (n > 0 && ok) {
		int64_t start = rest[0];
		for (size_t i = 1; i < n; i++) {
			if (rest[i] < start) {
				start = rest[i];
			}
		}
		for (int64_t v = start; v < start + w && ok; v++) {
			size_t i = 0;
			while (i < n && rest[i] != v) {
				i++;
			}
			if (i == n) {
				ok = false;
			} else {
				rest[i] = rest[--n];
			}
		}
	}
	free(rest);
	return ok;
}
