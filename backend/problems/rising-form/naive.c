#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t longest_rise(const int64_t *points, size_t points_len) {
	int64_t *best = malloc((points_len + 1) * sizeof *best);
	if (best == NULL) {
		abort();
	}
	int64_t most = 0;
	for (size_t i = 0; i < points_len; i++) {
		best[i] = 1;
		for (size_t j = 0; j < i; j++) {
			if (points[j] < points[i] && best[j] + 1 > best[i]) {
				best[i] = best[j] + 1;
			}
		}
		if (best[i] > most) {
			most = best[i];
		}
	}
	free(best);
	return most;
}
