#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t fewest_stickers(const int64_t *points, size_t points_len) {
	size_t n = points_len;
	int64_t *give = malloc((n + 1) * sizeof *give);
	if (give == NULL) {
		abort();
	}
	for (size_t i = 0; i < n; i++) {
		give[i] = i > 0 && points[i] > points[i - 1] ? give[i - 1] + 1 : 1;
	}
	int64_t total = 0;
	for (size_t i = n; i-- > 0;) {
		if (i + 1 < n && points[i] > points[i + 1] && give[i] <= give[i + 1]) {
			give[i] = give[i + 1] + 1;
		}
		total += give[i];
	}
	free(give);
	return total;
}
